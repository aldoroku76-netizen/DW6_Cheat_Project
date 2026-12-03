export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface Point2D {
  x: number;
  y: number;
}

const AZIMUTH_RAD = (42 * Math.PI) / 180;
const ELEVATION_RAD = (30 * Math.PI) / 180;
const COS_A = Math.cos(AZIMUTH_RAD);
const SIN_A = Math.sin(AZIMUTH_RAD);
const SIN_E = Math.sin(ELEVATION_RAD);

/**
 * Deterministic orthographic isometric projection matching wheresryan22/anatomy
 * convention (world x,y on bench plane, z vertical).
 */
export function projectIso(p: Vec3, originX = 184, originY = 126): Point2D {
  const rx = p.x * COS_A - p.y * SIN_A;
  const ry = p.x * SIN_A + p.y * COS_A;
  return {
    x: Math.round((originX + rx) * 10) / 10,
    y: Math.round((originY + ry * SIN_E - p.z) * 10) / 10,
  };
}

export function ptsToPoly(pts: Point2D[]): string {
  return pts.map((pt) => `${pt.x},${pt.y}`).join(" ");
}

export interface IsoBoxFaces {
  top: string;
  left: string;
  right: string;
  topCenter: Point2D;
}

export function extrudeBox(
  x: number,
  y: number,
  z: number,
  w: number,
  d: number,
  h: number
): IsoBoxFaces {
  const t0 = projectIso({ x, y, z: z + h });
  const t1 = projectIso({ x: x + w, y, z: z + h });
  const t2 = projectIso({ x: x + w, y: y + d, z: z + h });
  const t3 = projectIso({ x, y: y + d, z: z + h });

  const b1 = projectIso({ x: x + w, y, z });
  const b2 = projectIso({ x: x + w, y: y + d, z });
  const b3 = projectIso({ x, y: y + d, z });

  return {
    top: ptsToPoly([t0, t1, t2, t3]),
    left: ptsToPoly([t3, t2, b2, b3]),
    right: ptsToPoly([t1, t2, b2, b1]),
    topCenter: projectIso({ x: x + w / 2, y: y + d / 2, z: z + h }),
  };
}
