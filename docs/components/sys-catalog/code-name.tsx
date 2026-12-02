const typeKinds = new Set(['class', 'struct', 'union', 'enum', 'message', 'alias', 'type']);
const callableKinds = new Set(['method', 'function', 'operation', 'rpc']);

export function CodeName({ value, kind }: { value: string; kind: string }) {
  const tone = typeKinds.has(kind) ? 'type' : callableKinds.has(kind) ? 'call' : 'value';
  const parts = value.split('::');

  return <code className={`code-name code-${tone}`} title={value}>
    {parts.map((part, index) => {
      const qualified = index < parts.length - 1;
      return <span className={`code-part${qualified ? ' code-qualifier' : ''}`} key={index}>
        {part}{qualified && <span className="code-punctuation">::</span>}
      </span>;
    })}
  </code>;
}
