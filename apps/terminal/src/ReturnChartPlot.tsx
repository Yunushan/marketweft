import type { RefObject } from 'react'

export const WIDTH = 640
export const HEIGHT = 216

export function ReturnChartPlot({ canvas, label, xLabel, yLabel, xRange, yRange }: {
  canvas: RefObject<HTMLCanvasElement | null>
  label: string
  xLabel: string
  yLabel: string
  xRange: readonly [string, string]
  yRange: readonly [string, string]
}) {
  return <figure className="return-figure">
    <figcaption>{yLabel}</figcaption>
    <div className="return-plot">
      <div className="return-plot-range" aria-hidden="true">
        <span>{yRange[1]}</span><span>{yRange[0]}</span>
      </div>
      <canvas ref={canvas} width={WIDTH} height={HEIGHT} role="img" aria-label={label} />
      <div className="return-plot-ticks" aria-hidden="true">
        <span>{xRange[0]}</span><span>{xRange[1]}</span>
      </div>
      <p>{xLabel}</p>
    </div>
  </figure>
}
