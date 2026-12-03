// Host reason (ARC-03): provide a disposable loopback identity provider for the browser journey.
import http from "node:http";
import {createHash,generateKeyPairSync,randomBytes,sign} from "node:crypto";
import {once} from "node:events";
const json=value=>Buffer.from(JSON.stringify(value)).toString("base64url");
export async function localIssuer() {
  const {publicKey,privateKey}=generateKeyPairSync("ed25519");
  const client="cowork-browser-fixture", secret=randomBytes(24).toString("hex");
  const codes=new Map();
  let origin;
  const server=http.createServer(async(req,res)=>{
    const url=new URL(req.url,origin);
    const send=(code,body)=>{res.writeHead(code,{"content-type":"application/json"});res.end(JSON.stringify(body));};
    switch(url.pathname) {
    case "/.well-known/openid-configuration":
      return send(200,{issuer:origin,authorization_endpoint:origin+"/authorize",jwks_uri:origin+"/keys",token_endpoint:origin+"/token",response_types_supported:["code"],subject_types_supported:["public"],id_token_signing_alg_values_supported:["EdDSA"],token_endpoint_auth_methods_supported:["client_secret_basic"]});
    case "/keys":
      return send(200,{keys:[{...publicKey.export({format:"jwk"}),kid:"local",use:"sig",alg:"EdDSA"}]});
    case "/authorize": {
      const p=url.searchParams;
      const dest=new URL(p.get("redirect_uri"));
      if(p.get("client_id")!==client||dest.hostname!=="127.0.0.1"||dest.protocol!=="http:"||dest.pathname!=="/oidc/callback"||p.get("code_challenge_method")!=="S256") return send(400,{error:"invalid_request"});
      const code=randomBytes(24).toString("hex");
      codes.set(code,p);dest.searchParams.set("state",p.get("state"));dest.searchParams.set("code",code);
      res.writeHead(302,{location:dest.href});return res.end();
    }
    case "/token": {
      const chunks=[];for await(const chunk of req) chunks.push(chunk);
      const p=new URLSearchParams(Buffer.concat(chunks).toString());
      const request=codes.get(p.get("code"));
      codes.delete(p.get("code"));
      if(!request||req.headers.authorization!=="Basic "+Buffer.from(client+":"+secret).toString("base64")||createHash("sha256").update(p.get("code_verifier")||"").digest("base64url")!==request.get("code_challenge")||p.get("redirect_uri")!==request.get("redirect_uri")) return send(400,{error:"invalid_grant"});
      const now=Math.floor(Date.now()/1000);
      const body=json({alg:"EdDSA",kid:"local"})+"."+json({iss:origin,aud:client,sub:"local-test-subject",iat:now,exp:now+120,nonce:request.get("nonce")});
      return send(200,{token_type:"Bearer",access_token:randomBytes(24).toString("hex"),id_token:body+"."+sign(null,Buffer.from(body),privateKey).toString("base64url")});
    }
    default: return send(404,{});
    }
  });
  server.listen(0,"127.0.0.1");await once(server,"listening");origin="http://localhost:"+server.address().port;
  return {env:{RICHVIEW_OIDC_ISSUER:origin,RICHVIEW_OIDC_CLIENT_ID:client,RICHVIEW_OIDC_CLIENT_SECRET:secret},close:()=>new Promise(done=>server.close(done))};
}
