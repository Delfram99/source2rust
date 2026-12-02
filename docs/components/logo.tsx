import Image from 'next/image';
import { basePath } from '@/lib/shared';

export function Logo({ className = 'size-8' }: { className?: string }) {
  return (
    <Image
      src={`${basePath}/rs-mark.svg`}
      alt=""
      width={64}
      height={64}
      unoptimized
      className={`shrink-0 ${className}`}
    />
  );
}
