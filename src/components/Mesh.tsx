import { useEffect, useMemo } from "react";
import * as THREE from "three";
import type { MeshInfo } from "../types";

/** Builds a BufferGeometry from the flat arrays Rust sent over IPC. */
export default function Mesh({ mesh }: { mesh: MeshInfo }) {
  const geometry = useMemo(() => {
    const g = new THREE.BufferGeometry();
    g.setAttribute(
      "position",
      new THREE.Float32BufferAttribute(new Float32Array(mesh.vertices), 3)
    );
    g.setIndex(mesh.indices);
    // STL face normals are per-triangle; vertex normals give smooth shading.
    g.computeVertexNormals();
    return g;
  }, [mesh]);

  // Free GPU buffers when the geometry is replaced or unmounted.
  useEffect(() => () => geometry.dispose(), [geometry]);

  return (
    <mesh geometry={geometry}>
      <meshStandardMaterial color="#8a93a6" metalness={0.1} roughness={0.7} />
    </mesh>
  );
}
