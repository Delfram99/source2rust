import { source } from '@/lib/source';
import { DocsLayout } from 'fumadocs-ui/layouts/docs';
import { baseOptions } from '@/lib/layout.shared';
import { GameSearch, GameSelector } from '@/components/game-selector';
import { SearchTrigger } from 'fumadocs-ui/layouts/shared/slots/search-trigger';

export default function Layout({ children }: LayoutProps<'/docs'>) {
  return (
    <DocsLayout
      tree={source.getPageTree()}
      {...baseOptions()}
      tabs={false}
      slots={{ searchTrigger: { sm: SearchTrigger, full: GameSearch } }}
      sidebar={{ banner: <div className="md:hidden"><GameSelector /></div> }}
    >
      {children}
    </DocsLayout>
  );
}
