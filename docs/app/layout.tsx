import type { Metadata } from 'next';
import { Provider } from '@/components/provider';
import { basePath } from '@/lib/shared';
import './global.css';

export const metadata: Metadata = {
  title: { default: 'Source2Rust', template: '%s | Source2Rust' },
  description: 'Guides for building native Source 2 plugins in Rust.',
  icons: {
    icon: [
      { url: `${basePath}/rs-favicon.png`, type: 'image/png', sizes: '32x32' },
      { url: `${basePath}/rs-favicon.svg`, type: 'image/svg+xml', sizes: 'any' },
    ],
    apple: { url: `${basePath}/rs-apple-touch-icon.png`, sizes: '180x180' },
  },
};

export default function Layout({ children }: LayoutProps<'/'>) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body className="flex flex-col min-h-screen">
        <Provider>{children}</Provider>
      </body>
    </html>
  );
}
