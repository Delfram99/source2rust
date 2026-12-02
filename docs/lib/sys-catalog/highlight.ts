import { createHighlighterCore } from 'shiki/core';
import { createJavaScriptRegexEngine } from 'shiki/engine/javascript';
import { codeWrapping } from './wrap-code';

const highlighter = createHighlighterCore({
  engine: createJavaScriptRegexEngine({ forgiving: true }),
  themes: [import('shiki/themes/github-light.mjs'), import('shiki/themes/github-dark.mjs')],
  langs: [import('shiki/langs/rust.mjs'), import('shiki/langs/cpp.mjs'), import('shiki/langs/proto.mjs')],
});

export async function highlight(code: string, language: 'C++' | 'Protobuf' | 'Rust') {
  const lang = language === 'Rust' ? 'rust' : language === 'C++' ? 'cpp' : 'proto';
  return (await highlighter).codeToHtml(code, {
    lang, themes: { light: 'github-light', dark: 'github-dark' },
    includeExplanation: true, mergeWhitespaces: false, transformers: [codeWrapping()],
  });
}
