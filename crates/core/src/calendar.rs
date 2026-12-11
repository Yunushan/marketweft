use crate::{
    fundamentals::csv_rows,
    history::{decimal, exact_utc},
    universe::valid_id,
};
use std::collections::{BTreeMap, BTreeSet};

const HEADER: &str =
    "event_id,revision_id,country,event,unit,release_at,observed_at,forecast,actual,previous";

pub struct EconomicRevision {
    pub id: String,
    pub observed_at: i64,
    pub forecast: Option<i64>,
    pub actual: Option<i64>,
    pub previous: Option<i64>,
}

pub struct EconomicEvent {
    pub id: String,
    pub country: String,
    pub name: String,
    pub unit: String,
    pub release_at: i64,
    pub revisions: Vec<EconomicRevision>,
}

pub struct EconomicCalendar(Vec<EconomicEvent>);

impl EconomicCalendar {
    pub fn parse(csv: &str) -> Result<Self, String> {
        let mut events = BTreeMap::new();
        let mut revision_ids = BTreeSet::new();
        for row in csv_rows(csv, HEADER, "economic event")? {
            let (line, fields) = row?;
            let error = |message: &str| format!("Economic event line {line}: {message}");
            let [id, revision, country, name, unit, release, observed, forecast, actual, previous] =
                fields.as_slice()
            else {
                return Err(error("Expected ten fields."));
            };
            if !valid_id(id) || !valid_id(revision) || !revision_ids.insert((*id, *revision)) {
                return Err(error(
                    "Use a stable event ID and a distinct revision ID per event.",
                ));
            }
            if country.len() != 2
                || !country.bytes().all(|byte| byte.is_ascii_uppercase())
                || !valid_label(name, 120)
                || !valid_label(unit, 24)
            {
                return Err(error("Use a two-letter country code and nonempty event and unit labels without control characters."));
            }
            let release_at =
                exact_utc(release).ok_or_else(|| error("Use an exact UTC release time."))?;
            let observed_at =
                exact_utc(observed).ok_or_else(|| error("Use an exact UTC observation time."))?;
            let value = |text: &str| {
                if text.is_empty() {
                    Ok(None)
                } else {
                    decimal(text)
                        .map(Some)
                        .ok_or_else(|| error("Values require up to six decimal places."))
                }
            };
            let actual = value(actual)?;
            if actual.is_some() && observed_at < release_at {
                return Err(error("Actuals cannot be observed before release."));
            }
            let event = events.entry(*id).or_insert_with(|| EconomicEvent {
                id: (*id).into(),
                country: (*country).into(),
                name: (*name).into(),
                unit: (*unit).into(),
                release_at,
                revisions: Vec::new(),
            });
            if event.country != *country
                || event.name != *name
                || event.unit != *unit
                || event.release_at != release_at
            {
                return Err(error(
                    "Event metadata must stay consistent within an event ID.",
                ));
            }
            event.revisions.push(EconomicRevision {
                id: (*revision).into(),
                observed_at,
                forecast: value(forecast)?,
                actual,
                previous: value(previous)?,
            });
        }
        let mut events: Vec<_> = events.into_values().collect();
        for event in &mut events {
            event
                .revisions
                .sort_unstable_by_key(|revision| revision.observed_at);
            if event
                .revisions
                .windows(2)
                .any(|pair| pair[0].observed_at == pair[1].observed_at)
            {
                return Err(format!(
                    "Event {} has duplicate observation times.",
                    event.id
                ));
            }
        }
        events.sort_unstable_by(|a, b| (a.release_at, &a.id).cmp(&(b.release_at, &b.id)));
        Ok(Self(events))
    }

    pub fn visible(
        &self,
        from: i64,
        through: i64,
        known: i64,
    ) -> Result<impl Iterator<Item = (&EconomicEvent, &[EconomicRevision])>, String> {
        if from > through {
            return Err("Calendar start must be at or before the end.".into());
        }
        Ok(self.0.iter().filter_map(move |event| {
            if !(from..=through).contains(&event.release_at) {
                return None;
            }
            let end = event
                .revisions
                .partition_point(|revision| revision.observed_at <= known);
            (end > 0).then(|| (event, &event.revisions[..end]))
        }))
    }
}

fn valid_label(value: &str, max: usize) -> bool {
    !value.is_empty() && value.chars().count() <= max && !value.chars().any(char::is_control)
}
