import type { ShikiTransformer, ThemedToken } from 'shiki';

type Token = ThemedToken & { scope: string; literal: boolean };
type Group = { open: Token; close: Token; children: Part[] };
type Part = Token | Group;

const isGroup = (part: Part): part is Group => 'children' in part;
const length = (part: Part): number => isGroup(part)
  ? part.open.content.length + part.children.reduce((size, child) => size + length(child), 0) + part.close.content.length
  : part.content.length;
const whitespace = (part: Part) => !isGroup(part) && !part.literal && /^\s*$/.test(part.content);

function scopedTokens(tokens: ThemedToken[]): Token[] {
  return tokens.flatMap((token) => {
    let offset = token.offset;
    return (token.explanation ?? [{ content: token.content, scopes: [] }]).map((entry) => {
      const result = {
        ...token, content: entry.content, offset,
        scope: entry.scopes.at(-1)?.scopeName ?? '',
        literal: entry.scopes.some(({ scopeName }) => /^(string|comment)(\.|$)/.test(scopeName)),
      };
      offset += entry.content.length;
      return result;
    });
  });
}

function groups(tokens: Token[]): Part[] {
  const result: Part[] = [];
  const stack: { open: Token; parent: Part[]; children: Part[] }[] = [];
  let current = result;

  for (const token of tokens) {
    const bracket = !token.literal && token.scope.startsWith('punctuation.') && /^[()[\]<>]$/.test(token.content);
    if (bracket && '([<'.includes(token.content)) {
      const children: Part[] = [];
      stack.push({ open: token, parent: current, children });
      current = children;
    } else if (bracket && stack.length && '([<'.indexOf(stack.at(-1)!.open.content) === ')]>'.indexOf(token.content)) {
      const group = stack.pop()!;
      current = group.parent;
      current.push({ open: group.open, close: token, children: group.children });
    } else current.push(token);
  }

  // A source line can contain only one side of a multiline declaration.
  while (stack.length) {
    const group = stack.pop()!;
    group.parent.push(group.open, ...group.children);
  }
  return result;
}

export function wrapCodeLines(source: ThemedToken[][], width = 78): ThemedToken[][] {
  return source.flatMap((tokens) => {
    const text = tokens.map((token) => token.content).join('');
    if (text.length <= width || /^\s*#/.test(text)) return [tokens];
    const parts = groups(scopedTokens(tokens));
    const lines: ThemedToken[][] = [[]];
    let column = 0;
    const baseIndent = text.match(/^\s*/)?.[0].replaceAll('\t', '    ').length ?? 0;

    const append = (token: ThemedToken) => {
      lines.at(-1)!.push(token);
      column += token.content.length;
    };
    const newline = (indent: number) => {
      const line = lines.at(-1)!;
      while (line.length && /^\s*$/.test(line.at(-1)!.content)) line.pop();
      lines.push([{ content: ' '.repeat(indent), offset: 0 }]);
      column = indent;
    };
    const render = (part: Part, indent: number) => {
      if (!isGroup(part)) { append(part); return; }
      const expanded = part.children.some((child) => !whitespace(child)) && column + length(part) > width;
      append(part.open);
      if (expanded) newline(indent + 4);
      let afterBreak = expanded;
      for (const child of part.children) {
        if (afterBreak && whitespace(child)) continue;
        render(child, expanded ? indent + 4 : indent);
        afterBreak = expanded && !isGroup(child) && !child.literal && child.content === ',';
        if (afterBreak) newline(indent + 4);
      }
      if (expanded) {
        if (afterBreak) { lines.at(-1)![0].content = ' '.repeat(indent); column = indent; }
        else newline(indent);
      }
      append(part.close);
    };
    for (const part of parts) render(part, baseIndent);
    return lines;
  });
}

export function codeWrapping(): ShikiTransformer {
  return {
    tokens: wrapCodeLines,
    line(node, number) {
      const text = this.tokens[number - 1].map((token) => token.content).join('');
      const indent = text.match(/^\s*/)?.[0].replaceAll('\t', '    ').length ?? 0;
      node.properties.style = `--code-indent: ${indent}ch`;
    },
    span(node, _line, _column, _lineNode, token) {
      // Soft breaks affect layout only; identifiers and copied source stay intact.
      if (token.explanation?.some((entry) => entry.scopes.some(({ scopeName }) => /^(string|comment)(\.|$)/.test(scopeName)))) return;
      node.children = node.children.flatMap<(typeof node.children)[number]>((child) => {
        if (child.type !== 'text') return [child];
        const children: typeof node.children = [];
        let start = 0;
        const boundaries = child.value.length > 24
          ? /::|_|,|<|\(|(?<=[a-z\d])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])/g
          : /::|_|,|<|\(/g;
        for (const match of child.value.matchAll(boundaries)) {
          const end = match.index + match[0].length;
          children.push({ type: 'text', value: child.value.slice(start, end) });
          children.push({ type: 'element', tagName: 'wbr', properties: {}, children: [] });
          start = end;
        }
        children.push({ type: 'text', value: child.value.slice(start) });
        return children;
      });
    },
  };
}
