/**
 * The drum animation's timing, kept apart from the component so it can be reasoned about:
 * names flash fast, then slow down until the drum stops on the winner.
 */

/** How long the drum spins for each prize, in milliseconds. */
export const SPIN_MS = 2600;

/**
 * Delays between name changes: from 50 ms up to about 400 ms, easing out, adding up to
 * roughly `total` milliseconds.
 */
export function spinDelays(total: number = SPIN_MS): number[] {
  const delays: number[] = [];
  let elapsed = 0;
  while (elapsed < total) {
    const progress = elapsed / total;
    const delay = 50 + 350 * progress * progress;
    delays.push(delay);
    elapsed += delay;
  }
  return delays;
}

/** A name to flash that isn't the previous one, when there is a choice. */
export function nextName(names: string[], previous: string, random: () => number = Math.random): string {
  if (names.length < 2) return names[0] ?? "";
  let name = previous;
  while (name === previous) name = names[Math.floor(random() * names.length)] ?? "";
  return name;
}

export const sleep = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));
