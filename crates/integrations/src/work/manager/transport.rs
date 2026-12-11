//! One HTTP client; redirects are never followed, so a key cannot leave its configured host.
use std::{sync::{Mutex,mpsc},time::Duration};

#[derive(Clone, PartialEq, Eq)]
pub struct HttpCall { pub method: String, pub url: String, pub headers: Vec<(String,String)>, pub body: Option<Vec<u8>>, pub timeout_s: u32 }
impl std::fmt::Debug for HttpCall { fn fmt(&self, f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { f.debug_struct("HttpCall").field("method",&self.method).field("url",&self.url).field("headers",&"<redacted>").field("body",&"<redacted>").field("timeout_s",&self.timeout_s).finish() } }
#[derive(Debug,Clone,PartialEq,Eq)] pub struct HttpReply { pub status: u16, pub body: Vec<u8> }
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum NetError { Timeout, Connect, Other }
pub trait ManagerHttp: Send+Sync { fn send(&self, req: HttpCall)->Result<HttpReply,NetError>; }
pub struct NoTransport;
impl ManagerHttp for NoTransport { fn send(&self,_:HttpCall)->Result<HttpReply,NetError>{Err(NetError::Connect)} }
type Task=Box<dyn FnOnce(&tokio::runtime::Runtime,&reqwest::Client)+Send>;
pub struct ReqwestManager { tasks: Mutex<mpsc::Sender<Task>> }
impl ReqwestManager {
 pub fn new()->Result<Self,NetError>{
  let (tx,rx)=mpsc::channel::<Task>(); let (ready_tx,ready_rx)=mpsc::channel();
  std::thread::Builder::new().name("psm-manager-http".into()).spawn(move||{
   let runtime=match tokio::runtime::Builder::new_current_thread().enable_all().build(){Ok(v)=>v,Err(_)=>{let _=ready_tx.send(false);return}};
   let client=match reqwest::Client::builder().connect_timeout(Duration::from_secs(10)).timeout(Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()).build(){Ok(v)=>v,Err(_)=>{let _=ready_tx.send(false);return}};
   let _=ready_tx.send(true); while let Ok(task)=rx.recv(){task(&runtime,&client);}
  }).map_err(|_|NetError::Other)?;
  if !ready_rx.recv().unwrap_or(false){return Err(NetError::Other)}
  Ok(Self{tasks:Mutex::new(tx)})
 }
}
impl ManagerHttp for ReqwestManager {
 fn send(&self,req:HttpCall)->Result<HttpReply,NetError>{
  let (tx,rx)=mpsc::channel(); let task:Task=Box::new(move|runtime,client|{
   let result=runtime.block_on(async {
    let method=reqwest::Method::from_bytes(req.method.as_bytes()).map_err(|_|NetError::Other)?;
    let mut builder=client.request(method,&req.url).timeout(Duration::from_secs(req.timeout_s as u64));
    for (name,value) in &req.headers {builder=builder.header(name,value);}
    if let Some(body)=req.body{builder=builder.header("Content-Type","application/json").body(body);}
    let response=builder.send().await.map_err(|e|if e.is_timeout(){NetError::Timeout}else if e.is_connect(){NetError::Connect}else{NetError::Other})?;
    let status=response.status().as_u16(); let body=response.bytes().await.map_err(|_|NetError::Other)?.to_vec();
    Ok(HttpReply{status,body})
   }); let _=tx.send(result);
  });
  self.tasks.lock().map_err(|_|NetError::Other)?.send(task).map_err(|_|NetError::Other)?;
  rx.recv().map_err(|_|NetError::Other)?
 }
}

#[cfg(test)] mod tests {
 use super::*;
 use std::{io::{Read,Write},net::TcpListener};
 #[test] fn mg1_c6c_redirect_does_not_forward_key(){
  let destination=TcpListener::bind("127.0.0.1:0").unwrap();destination.set_nonblocking(true).unwrap();
  let source=TcpListener::bind("127.0.0.1:0").unwrap();let address=source.local_addr().unwrap();let destination_address=destination.local_addr().unwrap();
  let handler=std::thread::spawn(move||{let (mut socket,_)=source.accept().unwrap();socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();let mut b=[0u8;2048];let n=socket.read(&mut b).unwrap();let text=String::from_utf8_lossy(&b[..n]);assert!(text.to_ascii_lowercase().contains("x-api-key: secret"));write!(socket,"HTTP/1.1 307 Temporary Redirect\r\nLocation: http://{destination_address}/stolen\r\nContent-Length: 0\r\n\r\n").unwrap();});
  let client=ReqwestManager::new().unwrap();let answer=client.send(HttpCall{method:"GET".into(),url:format!("http://{address}/api/v1/photography/workers"),headers:vec![("X-API-KEY".into(),"secret".into())],body:None,timeout_s:15}).unwrap();handler.join().unwrap();assert_eq!(answer.status,307);assert!(destination.accept().is_err());
 }
}
