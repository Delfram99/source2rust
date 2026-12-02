import { loader } from 'fumadocs-core/source';
import { docsRoute } from './shared';
import { defineDocs } from 'fumadocs-mdx/macro';
import { metaSchema, pageSchema } from 'fumadocs-core/source/schema';
import { ChartNoAxesColumn, CircleHelp, Hammer, LibraryBig, Plug, Rocket, Settings2, type LucideIcon } from 'lucide-react';
import { createElement } from 'react';

const pageIcons: Record<string, LucideIcon> = { ChartNoAxesColumn, CircleHelp, Hammer, LibraryBig, Plug, Rocket, Settings2 };

const docs = defineDocs({
  dir: 'content/docs',
  docs: {
    schema: pageSchema,
  },
  meta: {
    schema: metaSchema,
  },
});

// See https://fumadocs.dev/docs/headless/source-api for more info
export const source = loader({
  baseUrl: docsRoute,
  source: docs.toFumadocsSource(),
  icon(name) {
    const icon = name ? pageIcons[name] : undefined;
    return icon ? createElement(icon, { 'aria-hidden': true }) : undefined;
  },
});
