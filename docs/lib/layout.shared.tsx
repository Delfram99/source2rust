import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { appName, basePath, docsRoute, gitConfig } from './shared';
import { Logo } from '@/components/logo';
import { BookOpen } from 'lucide-react';

export function baseOptions(): BaseLayoutProps {
  return {
    nav: {
      title: <><Logo />{appName}</>,
      url: docsRoute,
    },
    githubUrl: `https://github.com/${gitConfig.user}/${gitConfig.repo}`,
    links: [
      {
        text: 'Rust API',
        icon: <BookOpen />,
        url: `${basePath}/rustdoc/source2rust_cs2/index.html`,
        external: true,
        active: 'none',
      },
    ],
  };
}
