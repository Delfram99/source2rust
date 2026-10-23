import { basePath } from '@/lib/shared';

export function Logo({ size = 32 }: { size?: number }) {
  return (
    <span
      aria-hidden="true"
      className="inline-block shrink-0"
      style={{
        width: size,
        height: size,
        backgroundColor: '#d27436',
        maskImage: `url(${basePath}/s2r-mark.png)`,
        maskSize: 'contain',
        maskRepeat: 'no-repeat',
      }}
    />
  );
}
