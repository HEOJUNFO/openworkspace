import { createSocket } from "node:dgram";
import { randomUUID } from "node:crypto";
import { once } from "node:events";

const local = "127.0.0.1";
const field = (text: string, name: string) => text.split("\r\n").find(line => line.toLowerCase().startsWith(name.toLowerCase() + ":"))?.split(":").slice(1).join(":").trim() ?? "";
const packet = (lines: string[], sdp = "") => [...lines, ...(sdp ? ["Content-Type: application/sdp"] : []), `Content-Length: ${Buffer.byteLength(sdp)}`, "", sdp].join("\r\n");

/** Test-only loopback endpoint. Never follows an address from a SIP header or SDP. */
export async function openPhonePeer(port: number, target: number, office = false) {
  let audioType = office ? 8 : 0;
  let reject = false;
  const sip = createSocket("udp4"), media = createSocket("udp4");
  sip.bind(port, local);
  await once(sip, "listening");
  media.bind(0, local);
  await once(media, "listening");
  const sdp = () => ["v=0", `o=phone 1 1 IN IP4 ${local}`, "s=Phone", `c=IN IP4 ${local}`, "t=0 0",
    `m=audio ${media.address().port} RTP/AVP ${audioType} 101`, ["a=rtpmap:", audioType, " ", audioType === 8 ? "PCMA/8000" : audioType === 9 ? "G722/8000" : audioType === 111 ? "opus/48000/2" : "PCMU/8000"].join(""), "a=rtpmap:101 telephone-event/8000",
    "a=fmtp:101 0-16", "a=sendrecv", ""].join("\r\n");
  const evidence = { probes: 0, invites: 0, accepted: 0, registered: 0, challenges: 0, audio: 0, digit: -1, answered: 0, released: 0, unknown: 0 };
  const contact = `<sip:office@${local}:${port}>`;
  const from = `<sip:+12025550144@${local}>;tag=local`;
  const via = () => `Via: SIP/2.0/UDP ${local}:${port};branch=z9hG4bK${randomUUID()}`;
  const send = (message: string) => sip.send(message, target, local);
  let destination = "", call = "", remote = "";
  function sendRequest(method: string, body = "") {
    send(packet([`${method} ${destination} SIP/2.0`, via(), "Max-Forwards: 70", `From: ${from}`, `To: ${remote}`, `Call-ID: ${call}`,
      `CSeq: ${method === "BYE" ? 2 : 1} ${method}`, `Contact: ${contact}`], body));
  }
  sip.on("message", (data, peer) => {
    if (peer.port !== target || peer.address !== local) return;
    const text = data.toString();
    const reply = (status: string, headers: string[] = [], body = "") => {
      const to = field(text, "To");
      send(packet([`SIP/2.0 ${status}`, `Via: ${field(text, "Via")}`, `From: ${field(text, "From")}`,
        `To: ${to}${to.includes("tag=") ? "" : ";tag=fixture"}`, `Call-ID: ${field(text, "Call-ID")}`, `CSeq: ${field(text, "CSeq")}`,
        `Contact: ${contact}`, ...headers], body));
    };
    if (text.startsWith("OPTIONS ")) {
      evidence.probes++;
      reply("200 OK");
    } else if (text.startsWith("REGISTER ")) {
      if (!field(text, "Authorization")) {
        evidence.challenges++;
        reply("401 Unauthorized", ['WWW-Authenticate: Digest realm="phone.test", nonce="registration", algorithm=MD5']);
      } else {
        evidence.registered++;
        reply("200 OK", ["Expires: 120"]);
      }
    } else if (text.startsWith("INVITE ")) {
      evidence.invites++;
      if (reject) {
        reply("403 Restricted by provider D60");
        return;
      }
      if (office && (!text.startsWith("INVITE sip:204@") || !field(text, "From").includes("sip:301@"))) {
        reply("403 Forbidden");
        return;
      }
      if (!office && !field(text, "Proxy-Authorization")) {
        evidence.challenges++;
        reply("407 Proxy Authentication Required", ['Proxy-Authenticate: Digest realm="phone.test", nonce="outbound", algorithm=MD5']);
      } else {
        evidence.accepted++;
        reply("180 Ringing");
        reply("200 OK", [], sdp());
      }
    } else if (text.startsWith("BYE ")) {
      evidence.released++;
      reply("200 OK");
    } else if (text.startsWith("SIP/2.0 200") && field(text, "CSeq") === "1 INVITE") {
      evidence.answered++;
      remote = field(text, "To");
      sendRequest("ACK");
    } else if (/^SIP\/2.0 [45]/.test(text)) evidence.unknown++;
  });
  media.on("message", (data, peer) => {
    if (peer.address !== local || data.length < 12) return;
    const pt = data[1] & 127;
    if (pt === audioType) {
      evidence.audio++;
      data.writeUInt32BE(4321, 8);
      media.send(data, peer.port, local);
    } else if (pt === 101) evidence.digit = data[12];
  });
  return {
    evidence,
    reject() { reject = true; },
    acceptAudio(pt: 0 | 8 | 9 | 111) { audioType = pt; },
    ring(number: string) {
      call = randomUUID();
      destination = `sip:${number}@${local}:${target}`;
      remote = `<${destination}>`;
      sendRequest("INVITE", sdp());
    },
    hangUp: () => sendRequest("BYE"),
    close() { media.close(); sip.close(); },
  };
}
