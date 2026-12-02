// Double-width arithmetic for exact products and rounding comparisons.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct WideUnsigned {
    high: u128,
    pub(crate) low: u128,
}

impl WideUnsigned {
    pub(crate) const ZERO: Self = Self { high: 0, low: 0 };

    pub(crate) fn product(left: u128, right: u128) -> Self {
        let mask = u128::from(u64::MAX);
        let left_low = left & mask;
        let right_low = right & mask;
        let bottom = left_low * right_low;
        let cross_left = (left >> 64) * right_low;
        let cross_right = left_low * (right >> 64);
        let middle = (bottom >> 64) + (cross_left & mask) + (cross_right & mask);
        Self {
            high: (left >> 64) * (right >> 64)
                + (cross_left >> 64)
                + (cross_right >> 64)
                + (middle >> 64),
            low: (middle << 64) | (bottom & mask),
        }
    }

    pub(crate) fn add(self, other: Self) -> Self {
        let (low, carry) = self.low.overflowing_add(other.low);
        Self {
            high: self.high + other.high + u128::from(carry),
            low,
        }
    }

    /// Divide by a positive u64, rounding to nearest with ties away from zero.
    pub(crate) fn rounded_div_u64(self, divisor: u64) -> Option<u128> {
        let divisor = u128::from(divisor);
        let mut quotient = self.high / divisor;
        let mut remainder = self.high % divisor;
        let mask = u128::from(u64::MAX);
        for limb in [self.low >> 64, self.low & mask] {
            let next = (remainder << 64) | limb;
            if quotient > mask {
                return None;
            }
            quotient = (quotient << 64) | (next / divisor);
            remainder = next % divisor;
        }
        quotient.checked_add(u128::from(remainder >= divisor.div_ceil(2)))
    }

    pub(crate) fn subtract(self, other: Self) -> Self {
        let (low, borrow) = self.low.overflowing_sub(other.low);
        Self {
            high: self.high - other.high - u128::from(borrow),
            low,
        }
    }

    pub(crate) fn times(self, factor: u128) -> Self {
        let product = Self::product(self.low, factor);
        Self {
            high: self.high * factor + product.high,
            low: product.low,
        }
    }
}
