//! HTTP-level Manager fake. Records only whether the key was sent, never its value.
use std::{collections::{HashMap,VecDeque},sync::Mutex};
use serde_json::{Value as Json,json};
use psm_integrations::work::manager::transport::{HttpCall,HttpReply,ManagerHttp,NetError};

#[derive(Debug,Clone,PartialEq)] pub struct FakeCall { pub method:String,pub host:String,pub path:String,pub query:Option<String>,pub activity_header:Option<String>,pub key_sent:bool,pub body:Option<Json> }
#[derive(Debug,Clone)] pub enum FakeAnswer { Reply(u16,Json), Raw(u16,Vec<u8>), Hang, Refuse }
pub struct FakeManager { calls:Mutex<Vec<FakeCall>>, scripts:Mutex<HashMap<String,VecDeque<FakeAnswer>>> }
impl Default for FakeManager {fn default()->Self{Self{calls:Mutex::new(vec![]),scripts:Mutex::new(HashMap::new())}}}
impl FakeManager {
 pub fn script(&self,route:&str,answers:Vec<FakeAnswer>){self.scripts.lock().unwrap().insert(route.into(),answers.into());}
 pub fn calls(&self)->Vec<FakeCall>{self.calls.lock().unwrap().clone()}
 pub fn calls_to(&self,route:&str)->Vec<FakeCall>{self.calls().into_iter().filter(|c|c.path==route).collect()}
 fn reply(status:u16,data:Json)->HttpReply{HttpReply{status,body:json!({"ok":true,"data":data,"warnings":[]}).to_string().into_bytes()}}
}
impl ManagerHttp for FakeManager {fn send(&self,req:HttpCall)->Result<HttpReply,NetError>{
 let (_,rest)=req.url.split_once("://").ok_or(NetError::Other)?;
 let (host,path_query)=rest.split_once('/').ok_or(NetError::Other)?;
 let (path,query)=path_query.split_once('?').map_or((path_query,None),|(p,q)|(p,Some(q)));
 let path=format!("/{path}"); let route=path.clone();
 let call=FakeCall{method:req.method,host:host.into(),path:path.clone(),query:query.map(str::to_owned),activity_header:req.headers.iter().find(|(k,_)|k.eq_ignore_ascii_case("X-Beyo-Activity")).map(|(_,v)|v.clone()),key_sent:req.headers.iter().any(|(k,_)|k.eq_ignore_ascii_case("X-API-KEY")),body:req.body.as_ref().and_then(|b|serde_json::from_slice(b).ok())};
 self.calls.lock().unwrap().push(call);
 if let Some(answer)=self.scripts.lock().unwrap().get_mut(&route).and_then(VecDeque::pop_front){return match answer{FakeAnswer::Reply(s,v)=>Ok(HttpReply{status:s,body:v.to_string().into_bytes()}),FakeAnswer::Raw(s,v)=>Ok(HttpReply{status:s,body:v}),FakeAnswer::Hang=>Err(NetError::Timeout),FakeAnswer::Refuse=>Err(NetError::Connect)}}
 if route=="/api/v1/photography/workers" {return Ok(Self::reply(200,json!({"workers":[{"workerId":"wrk-a","username":"photographer-a"},{"workerId":"wrk-b","username":"photographer-b"}]})))}
 if route=="/api/v1/photography/pause-reasons" {return Ok(Self::reply(200,json!({"pauseReasons":[{"pauseReasonId":"rsn-photos","name":"Product photos"}]})))}
 if route.starts_with("/api/v1/photography/workers/"){return Ok(Self::reply(200,json!({"applied":"started","activity":{"ownerInstanceId":"inst-1","current":null,"ended":null}})))}
 if route=="/api/v1/photography/items/status" {return Ok(Self::reply(200,json!({"photography":{"status":"open","stepState":"pending","photographyRef":"step-1","completedBefore":false}})))}
 if route=="/api/v1/photography/items/complete" {return Ok(Self::reply(200,json!({"result":"completed","photographyRef":"step-1","timeMarkedInaccurate":false})))}
 if route=="/api/v1/photography/items/mark-time-inaccurate" {return Ok(Self::reply(200,json!({"result":"marked","photographyRef":"step-1"})))}
 if route=="/api/v1/session-manager/items/search" {return Ok(Self::reply(200,json!({"items":[],"truncated":false})))}
 Err(NetError::Connect)
}}
