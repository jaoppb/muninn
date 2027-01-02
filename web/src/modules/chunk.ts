// A part of the app that is fetched when it is first needed, and kept once it has arrived.
interface Chunk<Value> {
  load: () => Promise<Value>;
  // What has arrived, to render it at once with no loading state in between.
  loaded: () => Value | undefined;
}

// A failed fetch is forgotten, so the next load asks again.
function chunk<Value>(importer: () => Promise<Value>): Chunk<Value> {
  let value: Value | undefined;
  let pending: Promise<Value> | undefined;
  const arrived = (found: Value): Value => {
    value = found;
    return found;
  };
  const failed = (error: unknown): never => {
    pending = undefined;
    throw error;
  };
  return {
    load(): Promise<Value> {
      pending ??= importer().then(arrived, failed);
      return pending;
    },
    loaded: (): Value | undefined => value,
  };
}

export { type Chunk, chunk };
