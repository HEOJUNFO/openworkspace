import { generateKeyPairSync, publicEncrypt, privateDecrypt, randomBytes, createCipheriv, createDecipheriv } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { setTimeout as wait } from 'node:timers/promises';
import assert from 'node:assert/strict';
import net from 'node:net';

async function fromPeer(name: string) {
  const base='https://api.github.com/repos/'+process.env.GITHUB_REPOSITORY+'/actions';
  const get=async(url:string)=>fetch(base+url,{headers:{authorization:'Bearer '+process.env.GH_TOKEN}, signal:AbortSignal.timeout(30000)});
  for(let i=0;i<90;i++) {
    const res=await get('/runs/'+process.env.GITHUB_RUN_ID+'/artifacts');
    if(res.ok){
      const data=await res.json();
      const match=data.artifacts.find((a:any)=>a.name===name+'-'+process.env.GITHUB_RUN_ATTEMPT);
      if(match){
        const archive=await get('/artifacts/'+Number(match.id)+'/zip');
        if(archive.ok){
          writeFileSync('peer.zip',Buffer.from(await archive.arrayBuffer()));
          return JSON.parse(execFileSync('unzip',['-p','peer.zip','public.json'],{encoding:'utf8'}));
        }
      }
    }
    await wait(8000);
  }
  throw Error('peer allocation expired');
}
function save(name:string,body:string) {writeFileSync(name,body,{mode:0o600})}
const read=(name:string)=>readFileSync(name,'utf8').trim();
const mode=process.argv[2];
if(mode==='init'){
  const pair=generateKeyPairSync('rsa',{modulusLength:3072});
  save('private.pem',pair.privateKey.export({type:'pkcs8',format:'pem'}).toString());
  save('public.json',JSON.stringify({pub:pair.publicKey.export({type:'spki',format:'pem'}),ssh:read('client.pub').split(' ').slice(0,2).join(' ')}));
}
if(mode==='reply'){
  const {pub,ssh}=await fromPeer('identity');
  assert.match(ssh,/^ssh-ed25519 [A-Za-z0-9+/=]+$/);
  save('authorized_keys','restrict,port-forwarding,permitopen="127.0.0.1:27144",permitopen="127.0.0.1:27145",permitopen="127.0.0.1:27146",permitlisten="127.0.0.1:27141",permitlisten="127.0.0.1:27142",permitlisten="127.0.0.1:27143",permitlisten="127.0.0.1:27147" '+ssh+'\n');
  const ip=execFileSync('ipconfig',['getifaddr','en0'],{encoding:'utf8'}).trim();
  assert.ok(net.isIPv4(ip)&&/^(10\.|172\.(1[6-9]|2\d|3[01])\.|192\.168\.)/.test(ip));
  const owner=execFileSync('id',['-un'],{encoding:'utf8'}).trim();
  const listener=net.createServer();
  await new Promise<void>(resolve=>listener.listen(0,ip,resolve));
  const port=listener.address().port;listener.close();
  save('address',ip);save('port',String(port));
  const secret=randomBytes(32).toString('hex');save('secret',secret);
  const key=randomBytes(32),iv=randomBytes(12),cipher=createCipheriv('aes-256-gcm',key,iv);
  const data=Buffer.concat([cipher.update(JSON.stringify({ip,port,owner,secret,host:read('host.pub').split(' ').slice(0,2).join(' ')})),cipher.final()]);
  save('public.json',JSON.stringify([publicEncrypt(pub,key),iv,cipher.getAuthTag(),data].map(b=>b.toString('base64'))));
}
if(mode==='accept'){
  const [enc,iv,tag,data]=(await fromPeer('offer')).map((s:string)=>Buffer.from(s,'base64'));
  const d=createDecipheriv('aes-256-gcm',privateDecrypt(read('private.pem'),enc),iv);
  d.setAuthTag(tag);
  const {ip,port,owner,secret,host}=JSON.parse(Buffer.concat([d.update(data),d.final()]).toString());
  save('known_hosts','['+ip+']:'+port+' '+host+'\n');
  save('address',ip);save('owner',owner);save('port',String(port));save('secret',secret);
}

