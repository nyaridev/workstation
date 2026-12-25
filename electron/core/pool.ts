// Pool: runs a slow job for each item, a few at a time.

/** Every result in the items' order. Each worker takes the next item when it's free, so one slow item doesn't hold up a
 *  fixed share of the rest. */
export async function pool<T, R>(items: T[], size: number, job: (item: T) => Promise<R>): Promise<R[]> {
  const results = new Array<R>(items.length);
  let next = 0;
  const worker = async () => {
    while (next < items.length) {
      const at = next++;
      results[at] = await job(items[at] as T);
    }
  };
  await Promise.all(Array.from({ length: Math.min(size, items.length) }, worker));
  return results;
}
