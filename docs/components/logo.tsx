import { basePath } from '@/lib/shared';

export function Logo({ className = 'size-8' }: { className?: string }) {
  return (
    <span
      aria-hidden="true"
      className={`inline-block shrink-0 ${className}`}
      style={{
        backgroundColor: '#d27436',
        maskImage: `url(${basePath}/rs-mark.png)`,
        maskSize: 'contain',
        maskRepeat: 'no-repeat',
      }}
    />
  );
}
