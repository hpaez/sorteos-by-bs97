/** Reading request bodies without trusting their size. */

/** Far more than any real request needs: 500 escaped characters, or a form with one token. */
export const MAX_BODY_BYTES = 8 * 1024;

/** The body, or `null` when it is over the limit. Stops reading as soon as it goes over. */
export async function readBody(request: Request): Promise<Uint8Array<ArrayBuffer> | null> {
  if (Number(request.headers.get("Content-Length")) > MAX_BODY_BYTES) {
    return null;
  }
  const body = new Uint8Array(MAX_BODY_BYTES);
  let size = 0;
  // Content-Length may be missing or false, so what arrives is counted too.
  const reader = request.body?.getReader();
  for (;;) {
    const chunk = await reader?.read();
    if (!chunk || chunk.done) {
      return body.slice(0, size);
    }
    if (size + chunk.value.byteLength > MAX_BODY_BYTES) {
      await reader?.cancel();
      return null;
    }
    body.set(chunk.value, size);
    size += chunk.value.byteLength;
  }
}
