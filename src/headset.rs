//! Experimental, read-only battery probing for the IO Graphite 2 FE receiver.
use std::ffi::CString;
use std::thread;
use std::time::Duration;
use anyhow::{Context, Result};
use hidapi::{HidApi, HidDevice};
pub const VID:u16=0x10D6; pub const PID:u16=0x4801;
const PAGE:u16=0xFF90; const USAGE:u16=1; const LEN:usize=64; const PRODUCT:&str="IO Graphite 2 FE";
#[derive(Debug,Clone)]
pub struct HidInterface { pub usage_page:u16,pub usage:u16,pub interface_number:i32,pub product:String,pub manufacturer:String,path:String }
pub fn enumerate()->Result<Vec<HidInterface>>{
 let api=HidApi::new().context("failed initializing HID API")?;
 Ok(api.device_list().filter(|d|d.vendor_id()==VID&&d.product_id()==PID).map(|d|HidInterface{
 usage_page:d.usage_page(),usage:d.usage(),interface_number:d.interface_number(),
 product:d.product_string().unwrap_or_default().to_string(),manufacturer:d.manufacturer_string().unwrap_or_default().to_string(),path:d.path().to_string_lossy().into_owned()
 }).collect())
}
fn hex(b:&[u8])->String{b.iter().map(|x|format!("{x:02X}")).collect::<Vec<_>>().join(" ")}
fn query(dev:&HidDevice,cmd:&[u8],name:&str)->Option<Vec<u8>>{
 let mut out=[0u8;LEN];out[..cmd.len()].copy_from_slice(cmd);
 if let Err(e)=dev.write(&out){tracing::warn!("Headset {name} write: {e}");return None}
 let mut b=vec![0u8;LEN];match dev.read_timeout(&mut b,650){
 Ok(n) if n>0=>{b.truncate(n);tracing::info!("Headset {name} reply: {}",hex(&b));Some(b)},
 Ok(_)=>{tracing::info!("Headset {name}: no reply");None},
 Err(e)=>{tracing::warn!("Headset {name} read: {e}");None}}
}
fn parse1(d:&[u8])->Option<u8>{(d.len()==64&&d.starts_with(&[0x55,0x65,0])&&(1..=100).contains(&d[3])).then_some(d[3])}
fn parse2(d:&[u8])->Option<u8>{if d.len()!=64||d[0]!=0x55||d[1]!=0x65{return None}let p=match d[3]{0|2|3=>d[2],4=>100,_=>return None};(1..=100).contains(&p).then_some(p)}
fn parse3(d:&[u8])->Option<u8>{if d.len()!=64||!d.starts_with(&[0x55,0x10,1])||d[4]!=1{return None}let p=d[7]&0x7f;(1..=100).contains(&p).then_some(p)}
pub fn probe_status()->String{
 let items=match enumerate(){Ok(x)=>x,Err(e)=>return format!("IO Graphite 2 FE: ошибка HID ({e})")};
 let Some(i)=items.iter().find(|x|x.usage_page==PAGE&&x.usage==USAGE&&x.product==PRODUCT)else{return if items.is_empty(){"IO Graphite 2 FE: приёмник не найден".into()}else{format!("IO Graphite 2 FE: HID найден ({} интерф.), FF90:0001 не найден",items.len())}};
 let p=match CString::new(i.path.as_bytes()){Ok(x)=>x,Err(_)=>return "IO Graphite 2 FE: некорректный HID-путь".into()};
 let api=match HidApi::new(){Ok(x)=>x,Err(e)=>return format!("IO Graphite 2 FE: ошибка HID ({e})")};
 let dev=match api.open_path(p.as_c_str()){Ok(x)=>x,Err(e)=>return format!("IO Graphite 2 FE: не удалось открыть HID ({e})")};
 let mut v=query(&dev,&[0x55,0x65,0,0],"55 65 00 00").and_then(|d|parse1(&d));
 if v.is_none(){v=query(&dev,&[0x55,0x65,1],"55 65 01").and_then(|d|parse2(&d))}
 if v.is_none(){let mut pre=[0u8;64];pre[..5].copy_from_slice(&[0x55,0xaa,0x55,0xaa,0x55]);if let Err(e)=dev.write(&pre){tracing::warn!("Headset prelude: {e}")}else{thread::sleep(Duration::from_millis(2500));v=query(&dev,&[0x55,0x10,1],"55 10 01").and_then(|d|parse3(&d));}}
 match v{Some(p)=>format!("IO Graphite 2 FE: {p}% (экспериментально)"),None=>"IO Graphite 2 FE: Нет данных".into()}
}
pub fn status()->String{match enumerate(){Ok(v)if v.is_empty()=>"IO Graphite 2 FE: приёмник не найден".into(),Ok(v)=>format!("IO Graphite 2 FE: HID найден ({} интерф.), ожидание опроса",v.len()),Err(e)=>format!("IO Graphite 2 FE: ошибка HID ({e})")}}
pub fn run_diag()->Result<()>{println!("\n=== IO Graphite 2 FE HID discovery ===");for(i,d)in enumerate()?.iter().enumerate(){println!("[{}] VID:PID={:04X}:{:04X} interface={} usage_page={:04X} usage={:04X} manufacturer={:?} product={:?}",i+1,VID,PID,d.interface_number,d.usage_page,d.usage,d.manufacturer,d.product);}println!("{}",probe_status());Ok(())}
