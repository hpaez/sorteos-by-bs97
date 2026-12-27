import { AnnouncementLimit } from "../src/limit";

/** The real limiter over storage in memory: one object per name, like Cloudflare's. */
export function fakeLimits(): DurableObjectNamespace {
  const objects = new Map<string, AnnouncementLimit>();
  const create = (): AnnouncementLimit => {
    const data = new Map<string, unknown>();
    const storage = {
      get: async (key: string) => data.get(key),
      put: async (key: string, value: unknown) => void data.set(key, value),
      setAlarm: async () => undefined,
    };
    return new AnnouncementLimit({ storage } as unknown as DurableObjectState);
  };
  return {
    idFromName: (name: string) => name,
    get: (name: string) => {
      const object = objects.get(name) ?? create();
      objects.set(name, object);
      return object;
    },
  } as unknown as DurableObjectNamespace;
}
