import type { DrawOp } from "../types";

interface Props {
  visible: boolean;
  ops: DrawOp[];
}

function strokeColor(op: DrawOp): string {
  return ("color" in op ? op.color : undefined) ?? "#22d3ee";
}

export function Overlay({ visible, ops }: Props) {
  if (!visible) return null;
  return (
    <div className="overlay" aria-hidden="true">
      <svg width="100%" height="100%" viewBox="0 0 1920 1080" preserveAspectRatio="none">
        {ops.map((op, index) => {
          const color = strokeColor(op);
          switch (op.kind) {
            case "rect":
              return (
                <rect
                  key={index}
                  x={op.x}
                  y={op.y}
                  width={op.w}
                  height={op.h}
                  fill="none"
                  stroke={color}
                  strokeWidth={3}
                  rx={4}
                />
              );
            case "circle":
              return (
                <circle
                  key={index}
                  cx={op.cx}
                  cy={op.cy}
                  r={op.r}
                  fill="none"
                  stroke={color}
                  strokeWidth={3}
                />
              );
            case "arrow":
              return (
                <line
                  key={index}
                  x1={op.x1}
                  y1={op.y1}
                  x2={op.x2}
                  y2={op.y2}
                  stroke={color}
                  strokeWidth={3}
                  markerEnd="url(#arrowhead)"
                />
              );
            case "text":
              return (
                <text key={index} x={op.x} y={op.y} fill={color} fontSize={18}>
                  {op.text}
                </text>
              );
            case "path":
              return (
                <polyline
                  key={index}
                  points={op.points.map(([x, y]) => `${x},${y}`).join(" ")}
                  fill="none"
                  stroke={color}
                  strokeWidth={2}
                />
              );
            case "clear":
              // Clear is a no-op annotation op; the backend replaces the op
              // list when the overlay is cleared.
              return null;
          }
        })}
        <defs>
          <marker
            id="arrowhead"
            markerWidth="8"
            markerHeight="8"
            refX="6"
            refY="3"
            orient="auto"
          >
            <polygon points="0 0, 8 3, 0 6" fill="#22d3ee" />
          </marker>
        </defs>
      </svg>
    </div>
  );
}
