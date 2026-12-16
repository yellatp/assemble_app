import type { CSSProperties } from "react";

const VIEWBOX = 200;
const H_PADDING = 14;
const BASELINE_Y = 162;
const DOT_FILL = 0.77;
const SIGMA = 0.34;

type LogoDot = {
  cx: string;
  cy: string;
  r: string;
  col: number;
};

// Adaptive dot matrix: fewer columns at micro sizes so dots stay crisp.
function buildDots(sizeHint: number): LogoDot[] {
  let cols = 37;
  let maxRows = 21;
  if (sizeHint <= 28) {
    cols = 15;
    maxRows = 9;
  } else if (sizeHint <= 40) {
    cols = 21;
    maxRows = 12;
  } else if (sizeHint <= 64) {
    cols = 27;
    maxRows = 16;
  }
  if (cols % 2 === 0) cols += 1;

  const usableWidth = VIEWBOX - H_PADDING * 2;
  const pitch = usableWidth / (cols - 1);
  const radius = pitch * DOT_FILL * 0.5;
  const halfSpan = (cols - 1) / 2;
  const dots: LogoDot[] = [];

  for (let col = 0; col < cols; col++) {
    const xNorm = halfSpan > 0 ? (col - halfSpan) / halfSpan : 0;
    const rawGaussian = Math.exp(-0.5 * Math.pow(xNorm / SIGMA, 2));
    const crowned = Math.min(1, rawGaussian / 0.965);
    const rowCount = Math.max(1, Math.round(crowned * maxRows));
    const cx = H_PADDING + col * pitch;
    for (let row = 0; row < rowCount; row++) {
      const cy = BASELINE_Y - row * pitch;
      dots.push({
        cx: cx.toFixed(2),
        cy: cy.toFixed(2),
        r: radius.toFixed(2),
        col,
      });
    }
  }
  return dots;
}

export function LogoMark({ width = 48 }: { width?: number }) {
  const dots = buildDots(width);
  return (
    <svg
      className="assemble-svg"
      viewBox={`0 0 ${VIEWBOX} ${VIEWBOX}`}
      width={width}
      height={width}
      role="img"
      aria-label="Assemble — Initiate · Gradient · Propagate"
    >
      {dots.map((dot, index) => (
        <circle
          key={index}
          className="assemble-dot"
          cx={dot.cx}
          cy={dot.cy}
          r={dot.r}
          style={{ "--col": dot.col } as CSSProperties}
        />
      ))}
    </svg>
  );
}
