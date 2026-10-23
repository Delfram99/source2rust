import Link from 'next/link';
import { basePath, docsRoute } from '@/lib/shared';

export default function IndexPage() {
  // Static hosts cannot run Next.js server redirects. This also works without JavaScript.
  return (
    <>
      <meta httpEquiv="refresh" content={`0;url=${basePath}${docsRoute}/`} />
      <Link href={docsRoute}>Open documentation</Link>
    </>
  );
}
