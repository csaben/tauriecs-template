import { Instance, Instances } from "@react-three/drei";

interface SpheresProps {
  positions: [number, number, number][];
  radius: number;
}

/**
 * Renders all spawned spheres as GPU instances of one geometry/material.
 * Same code path whether there are 5 spheres or 5000.
 */
export default function Spheres({ positions, radius }: SpheresProps) {
  return (
    <Instances limit={100000} range={positions.length}>
      <sphereGeometry args={[radius, 12, 12]} />
      <meshStandardMaterial color="#ff8c42" roughness={0.4} />
      {positions.map((p, i) => (
        <Instance key={i} position={p} />
      ))}
    </Instances>
  );
}
