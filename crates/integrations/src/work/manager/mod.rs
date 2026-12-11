pub mod address;
pub mod hours;
pub mod transport;
pub mod wire;

use std::sync::Arc;
use psm_core::{domain::work::*,ports::{secrets::SecretStore,work::{ItemSupplier,WorkTracker}}};
use serde_json::Value as Json;
use transport::{HttpCall,ManagerHttp,NetError};

pub struct ManagerAdapter { http:Arc<dyn ManagerHttp>, secrets:Arc<dyn SecretStore>, settings:WorkSettings }
impl ManagerAdapter {
 pub fn new(http:Arc<dyn ManagerHttp>,secrets:Arc<dyn SecretStore>,settings:WorkSettings)->Self{Self{http,secrets,settings}}
 fn call(&self,method:&str,path:&str,body:Option<Json>,kind:CallKind)->Result<Json,WorkError>{
  let server=address::checked_server(&self.settings.server).ok_or(WorkError::NotConfigured)?;
  let url=format!("{server}/api/v1/{path}");
  let key=self.secrets.get(KEY_ACCOUNT).map_err(|_|WorkError::NotConfigured)?.ok_or(WorkError::NotConfigured)?;
  let headers=vec![("X-API-KEY".into(),key),("X-Beyo-Activity".into(),match kind{CallKind::User=>"user",CallKind::Background=>"background"}.into()),("Accept".into(),"application/json".into())];
  let reply=self.http.send(HttpCall{method:method.into(),url,headers,body:body.map(|b|b.to_string().into_bytes()),timeout_s:15}).map_err(|e|match e{NetError::Timeout|NetError::Connect=>WorkError::Asleep,NetError::Other=>WorkError::BadReply("transport".into())})?;
  wire::classify(reply.status,&reply.body)
 }
 fn wake_call(&self,method:&str,path:&str)->Result<WakeStatus,WakeError>{
  let server=address::checked_server(&self.settings.wake_server).ok_or(WakeError::Unavailable)?;
  let reply=self.http.send(HttpCall{method:method.into(),url:format!("{server}/system/{path}"),headers:vec![("Accept".into(),"application/json".into())],body:None,timeout_s:15}).map_err(|_|WakeError::RateLimited)?;
  if reply.status==429||reply.status>=500{return Err(WakeError::RateLimited)}
  if matches!(reply.status,403|404){return Err(WakeError::Refused(reply.status))}
  if reply.status!=200{return Err(WakeError::Unavailable)}
  let json:Json=serde_json::from_slice(&reply.body).map_err(|_|WakeError::Unavailable)?;
  Ok(wire::wake(&json))
 }
}
impl WorkTracker for ManagerAdapter {
 fn put_activity(&self,req:&ActivityRequest,kind:CallKind)->Result<ActivityAnswer,WorkError>{let d=self.call("PUT",&format!("photography/workers/{}/activity",req.worker_id),Some(wire::activity_body(req,self.settings.pause_reason.as_ref().map(|r|r.id.as_str()).unwrap_or(""))),kind)?;wire::activity_answer(&d)}
 fn read_activity(&self,worker_id:&str,kind:CallKind)->Result<ActivityState,WorkError>{let d=self.call("GET",&format!("photography/workers/{worker_id}/activity"),None,kind)?;wire::activity_state(d.get("activity").ok_or_else(||WorkError::BadReply("activity".into()))?)}
 fn complete(&self,req:&CompletionRequest)->Result<CompletionAnswer,WorkError>{wire::completion(&self.call("POST","photography/items/complete",Some(wire::completion_body(req)),CallKind::Background)?)}
 fn mark_inaccurate(&self,req:&MarkRequest,kind:CallKind)->Result<MarkAnswer,WorkError>{wire::mark(&self.call("POST","photography/items/mark-time-inaccurate",Some(wire::mark_body(req)),kind)?)}
 fn item_status(&self,item:&ItemRef,kind:CallKind)->Result<ItemStatus,WorkError>{wire::status(&self.call("GET",&format!("photography/items/status?{}",wire::item_query(item)),None,kind)?)}
 fn workers(&self,kind:CallKind)->Result<Vec<Photographer>,WorkError>{wire::workers(&self.call("GET","photography/workers",None,kind)?)}
 fn pause_reasons(&self,worker_id:&str,kind:CallKind)->Result<Vec<PauseReasonChoice>,WorkError>{wire::reasons(&self.call("GET",&format!("photography/pause-reasons?workerId={worker_id}"),None,kind)?)}
 fn wake(&self)->Result<WakeStatus,WakeError>{self.wake_call("POST","wake")}
 fn wake_status(&self)->Result<WakeStatus,WakeError>{self.wake_call("GET","status")}
 fn awake_hours(&self,now_ms:i64)->AwakeHours{hours::awake_hours(now_ms)}
}
impl ItemSupplier for ManagerAdapter {
 fn search(&self,text:&str)->Result<SupplierPage,WorkError>{let Some(text)=psm_core::mechanisms::work::search_text(text) else{return Ok(SupplierPage{hits:vec![],truncated:false})};let mut url=reqwest::Url::parse("https://example.invalid").expect("URL");url.query_pairs_mut().append_pair("q",text);wire::search(&self.call("GET",&format!("session-manager/items/search?{}",url.query().unwrap_or("")),None,CallKind::User)?)}
 fn preview(&self,preview:&PreviewRef)->Result<Vec<u8>,WorkError>{let url=reqwest::Url::parse(&preview.url).map_err(|_|WorkError::BadReply("preview URL".into()))?;if url.scheme()!="https"{return Err(WorkError::BadReply("preview URL".into()))}let reply=self.http.send(HttpCall{method:"GET".into(),url:preview.url.clone(),headers:vec![],body:None,timeout_s:15}).map_err(|_|WorkError::Asleep)?;if reply.status!=200{return Err(WorkError::BadReply("preview".into()))}Ok(reply.body)}
}
