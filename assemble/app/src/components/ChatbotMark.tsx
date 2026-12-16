import { useEffect, useRef, type CSSProperties } from "react";

const COLS = 37;
const MAX_ROWS = 21;
const SIGMA = 6.2;
const STEP = 5.4;
const RADIUS = 2.05;
const CENTER_X = 120;
const BASELINE_Y = 136;

const EYES = [
  { x: 106.5, y: 96, clearRadius: 11.2 },
  { x: 133.5, y: 96, clearRadius: 11.2 },
];

type ChatbotDot = {
  cx: string;
  cy: string;
  col: number;
  dist: string;
};

function buildDots(): ChatbotDot[] {
  const half = (COLS - 1) / 2;
  const dots: ChatbotDot[] = [];
  for (let col = 0; col < COLS; col++) {
    const dist = Math.abs(col - half);
    const effectiveDist = Math.max(0, dist - 0.85);
    const rawHeight = MAX_ROWS * Math.exp(-(effectiveDist * effectiveDist) / (2 * SIGMA * SIGMA));
    const rows = Math.max(1, Math.round(rawHeight));
    const cx = CENTER_X + (col - half) * STEP;
    for (let row = 0; row < rows; row++) {
      const cy = BASELINE_Y - row * STEP;
      const hitsEye = EYES.some((eye) => Math.hypot(cx - eye.x, cy - eye.y) < eye.clearRadius);
      if (hitsEye) continue;
      dots.push({ cx: cx.toFixed(2), cy: cy.toFixed(2), col, dist: dist.toFixed(1) });
    }
  }
  return dots;
}

const DOTS = buildDots();

export function ChatbotMark({
  thinking = false,
  width = 96,
}: {
  thinking?: boolean;
  width?: number;
}) {
  const ref = useRef<SVGSVGElement>(null);

  useEffect(() => {
    const svg = ref.current;
    if (!svg) return undefined;
    const pupils = Array.from(svg.querySelectorAll<SVGGElement>(".bot-pupil-group"));
    const onMove = (event: PointerEvent) => {
      const rect = svg.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      const eyeCenterX = rect.left + rect.width * 0.5;
      const eyeCenterY = rect.top + rect.height * 0.6;
      const dx = event.clientX - eyeCenterX;
      const dy = event.clientY - eyeCenterY;
      const distance = Math.hypot(dx, dy);
      if (distance < 360) {
        const angle = Math.atan2(dy, dx);
        const maxOffset = 2.8;
        const strength = Math.min(1, distance / 140) * maxOffset;
        const ox = (Math.cos(angle) * strength).toFixed(2);
        const oy = (Math.sin(angle) * strength).toFixed(2);
        pupils.forEach((pupil) => {
          pupil.style.animation = "none";
          pupil.style.transform = `translate(${ox}px, ${oy}px)`;
        });
      } else {
        pupils.forEach((pupil) => {
          pupil.style.animation = "";
          pupil.style.transform = "";
        });
      }
    };
    window.addEventListener("pointermove", onMove, { passive: true });
    return () => window.removeEventListener("pointermove", onMove);
  }, []);

  const height = Math.round((width * 160) / 240);

  return (
    <svg
      ref={ref}
      viewBox="0 0 240 160"
      width={width}
      height={height}
      role="img"
      aria-label="Assemble AI Assistant"
      className={`assemble-chatbot-mark${thinking ? " is-thinking" : ""}`}
    >
      <g>
        {DOTS.map((dot, index) => (
          <circle
            key={index}
            className="assemble-chatbot-dot"
            cx={dot.cx}
            cy={dot.cy}
            r={RADIUS}
            style={{ "--col": dot.col, "--dist": dot.dist } as CSSProperties}
          />
        ))}
      </g>
      <g aria-hidden="true">
        <g className="bot-eye-group">
          <circle cx="106.5" cy="96" r="10.5" fill="#18221B" />
          <circle cx="106.5" cy="96" r="8.6" fill="#FFFFFF" />
          <g className="bot-pupil-group">
            <circle cx="106.5" cy="96" r="4.4" fill="#18221B" />
            <circle cx="108.1" cy="94.2" r="1.5" fill="#FFFFFF" />
          </g>
        </g>
        <g className="bot-eye-group">
          <circle cx="133.5" cy="96" r="10.5" fill="#18221B" />
          <circle cx="133.5" cy="96" r="8.6" fill="#FFFFFF" />
          <g className="bot-pupil-group">
            <circle cx="133.5" cy="96" r="4.4" fill="#18221B" />
            <circle cx="135.1" cy="94.2" r="1.5" fill="#FFFFFF" />
          </g>
        </g>
      </g>
    </svg>
  );
}
