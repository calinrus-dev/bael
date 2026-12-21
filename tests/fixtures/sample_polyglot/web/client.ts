export interface FrameSample {
  readonly frameIndex: number;
  readonly gpuMs: number;
}

export function averageGpuMs(samples: readonly FrameSample[]): number {
  if (samples.length === 0) return 0;
  return samples.reduce((acc, s) => acc + s.gpuMs, 0) / samples.length;
}
