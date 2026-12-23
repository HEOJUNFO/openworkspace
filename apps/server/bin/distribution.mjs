import { resolve } from "node:path";

export const primaryPackage = "openworkspace.io";
export const fullPackage = "@openworkspace.io/full";

export function serverPackage(name) {
  if (name === primaryPackage || name === fullPackage) return name;
  throw new Error("Unknown Open Workspace server package.");
}

// A scoped package is one directory deeper under the service's node_modules.
export function serviceRelease(root, name) {
  return resolve(root, serverPackage(name) === fullPackage ? "../../.." : "../..");
}
