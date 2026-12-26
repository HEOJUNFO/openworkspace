/** A URL copied from a loopback origin points to the recipient's own machine. */
export function localDemoHost(hostname: string) {
  const host = hostname.toLowerCase().replace(/\.$/, "");
  return host === "localhost" || host.endsWith(".localhost") || /^127(?:\.\d{1,3}){3}$/.test(host)
    || host === "[::1]" || host === "::1" || /^\[::ffff:7f[\da-f]{2}:[\da-f]{1,4}\]$/.test(host)
    || host === "0.0.0.0" || host === "[::]";
}
