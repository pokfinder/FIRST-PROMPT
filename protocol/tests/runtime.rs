use first_prompt::process;
use solana_program_test::{processor, ProgramTest, ProgramTestContext};
use solana_sdk::{account::Account, clock::Clock, instruction::{AccountMeta,Instruction}, pubkey::Pubkey, signature::{Keypair,Signer}, transaction::Transaction};
use solana_system_interface::program as system_program;
const OPEN:i64=1798779600;
fn claim(id:Pubkey,payer:Pubkey,wallet:Pubkey)->Instruction{
 let state=Pubkey::find_program_address(&[b"distribution"],&id).0;
 let receipt=Pubkey::find_program_address(&[b"receipt",wallet.as_ref()],&id).0;
 Instruction{program_id:id,accounts:vec![AccountMeta::new(payer,true),AccountMeta::new(state,false),AccountMeta::new_readonly(wallet,true),AccountMeta::new(receipt,false),AccountMeta::new_readonly(system_program::id(),false)],data:vec![1]}
}
async fn submit(c:&mut ProgramTestContext,id:Pubkey,w:&Keypair)->bool{
 let ix=claim(id,c.payer.pubkey(),w.pubkey());
 let hash=c.banks_client.get_latest_blockhash().await.unwrap();
 let tx=Transaction::new_signed_with_payer(&[ix],Some(&c.payer.pubkey()),&[&c.payer,w],hash);
 c.banks_client.process_transaction(tx).await.is_ok()
}
#[tokio::test]
async fn final_pass_and_prefunding(){
 let id=Pubkey::new_unique();let a=Keypair::new();let b=Keypair::new();
 let state=Pubkey::find_program_address(&[b"distribution"],&id).0;
 let receipt=Pubkey::find_program_address(&[b"receipt",a.pubkey().as_ref()],&id).0;
 let mut t=test_program(id);
 t.add_account(state,Account{lamports:10_000_000,data:2026u16.to_le_bytes().to_vec(),owner:id,executable:false,rent_epoch:0});
 for w in [&a,&b]{t.add_account(w.pubkey(),Account{lamports:10_000_000,data:vec![],owner:system_program::id(),executable:false,rent_epoch:0});}
 t.add_account(receipt,Account{lamports:10_000_000,data:vec![],owner:system_program::id(),executable:false,rent_epoch:0});
 let mut c=t.start_with_context().await;
 let mut clock:Clock=c.banks_client.get_sysvar().await.unwrap();clock.unix_timestamp=OPEN-1;c.set_sysvar(&clock);
 assert!(!submit(&mut c,id,&a).await);
 clock.unix_timestamp=OPEN;c.set_sysvar(&clock);
 // Distinct blockhash avoids replay of the earlier failed transaction.
 c.warp_to_slot(100).unwrap();clock.slot=100;c.set_sysvar(&clock);
 assert!(submit(&mut c,id,&a).await);
 assert!(!submit(&mut c,id,&b).await);
 let s=c.banks_client.get_account(state).await.unwrap().unwrap();
 assert_eq!(s.data,2027u16.to_le_bytes());
 let r=c.banks_client.get_account(receipt).await.unwrap().unwrap();
 assert_eq!(r.owner,id);assert_eq!(&r.data[..32],a.pubkey().as_ref());assert_eq!(&r.data[32..],&2027u16.to_le_bytes());
}

#[tokio::test]
async fn duplicate_and_atomic_rollback(){
 let id=Pubkey::new_unique();let a=Keypair::new();let b=Keypair::new();
 let state=Pubkey::find_program_address(&[b"distribution"],&id).0;
 let receipt=Pubkey::find_program_address(&[b"receipt",b.pubkey().as_ref()],&id).0;
 let mut t=test_program(id);
 t.add_account(state,Account{lamports:10_000_000,data:0u16.to_le_bytes().to_vec(),owner:id,executable:false,rent_epoch:0});
 for w in [&a,&b]{t.add_account(w.pubkey(),Account{lamports:10_000_000,data:vec![],owner:system_program::id(),executable:false,rent_epoch:0});}
 let mut c=t.start_with_context().await;
 let mut clock:Clock=c.banks_client.get_sysvar().await.unwrap();clock.unix_timestamp=OPEN;c.set_sysvar(&clock);
 assert!(submit(&mut c,id,&a).await);
 c.warp_to_slot(100).unwrap();clock.slot=100;c.set_sysvar(&clock);
 assert!(!submit(&mut c,id,&a).await);
 assert_eq!(c.banks_client.get_account(state).await.unwrap().unwrap().data,1u16.to_le_bytes());
 let ix=claim(id,c.payer.pubkey(),b.pubkey());
 let bad=Instruction{program_id:id,accounts:ix.accounts.clone(),data:vec![255]};
 let hash=c.banks_client.get_latest_blockhash().await.unwrap();
 let tx=Transaction::new_signed_with_payer(&[ix,bad],Some(&c.payer.pubkey()),&[&c.payer,&b],hash);
 assert!(c.banks_client.process_transaction(tx).await.is_err());
 assert_eq!(c.banks_client.get_account(state).await.unwrap().unwrap().data,1u16.to_le_bytes());
 assert!(c.banks_client.get_account(receipt).await.unwrap().is_none());
 assert!(submit(&mut c,id,&b).await);
 assert_eq!(c.banks_client.get_account(state).await.unwrap().unwrap().data,2u16.to_le_bytes());
}

#[tokio::test]
async fn competing_final_pass(){
 let id=Pubkey::new_unique();let a=Keypair::new();let b=Keypair::new();
 let state=Pubkey::find_program_address(&[b"distribution"],&id).0;
 let mut t=test_program(id);
 t.add_account(state,Account{lamports:10_000_000,data:2026u16.to_le_bytes().to_vec(),owner:id,executable:false,rent_epoch:0});
 for w in [&a,&b]{t.add_account(w.pubkey(),Account{lamports:10_000_000,data:vec![],owner:system_program::id(),executable:false,rent_epoch:0});}
 let c=t.start_with_context().await;
 let mut clock:Clock=c.banks_client.get_sysvar().await.unwrap();clock.unix_timestamp=OPEN;c.set_sysvar(&clock);
 let hash=c.banks_client.get_latest_blockhash().await.unwrap();
 let txa=Transaction::new_signed_with_payer(&[claim(id,a.pubkey(),a.pubkey())],Some(&a.pubkey()),&[&a],hash);
 let txb=Transaction::new_signed_with_payer(&[claim(id,b.pubkey(),b.pubkey())],Some(&b.pubkey()),&[&b],hash);
 let other=c.banks_client.clone();
 let (ra,rb)=tokio::join!(c.banks_client.process_transaction(txa),other.process_transaction(txb));
 assert_ne!(ra.is_ok(),rb.is_ok());
 assert_eq!(c.banks_client.get_account(state).await.unwrap().unwrap().data,2027u16.to_le_bytes());
 for (w,ok) in [(&a,ra.is_ok()),(&b,rb.is_ok())]{
 let key=Pubkey::find_program_address(&[b"receipt",w.pubkey().as_ref()],&id).0;
 assert_eq!(c.banks_client.get_account(key).await.unwrap().is_some(),ok);
 }
}

fn test_program(id:Pubkey)->ProgramTest {
 if std::env::var_os("FIRST_PROMPT_SBF").is_some() {
   ProgramTest::new("first_prompt",id,None)
 } else {
   ProgramTest::new("first_prompt",id,processor!(process))
 }
}

#[tokio::test]
async fn lean_reference_vectors(){
 let Ok(path)=std::env::var("FIRST_PROMPT_VECTORS") else {
   assert!(std::env::var_os("FIRST_PROMPT_SBF").is_none(),"SBF requires Lean vectors");
   return
 };
 let vectors=std::fs::read_to_string(path).unwrap();
 let mut seen=0;
 for line in vectors.lines(){
   let v:Vec<i64>=line.split(',').map(|x|x.parse().unwrap()).collect();
   assert_eq!(v.len(),5);
   let (now,n,dup,err,next)=(v[0],v[1] as u16,v[2]!=0,v[3] as u32,v[4] as u16);
   let id=Pubkey::new_unique();let w=Keypair::new();
   let state=Pubkey::find_program_address(&[b"distribution"],&id).0;
   let receipt=Pubkey::find_program_address(&[b"receipt",w.pubkey().as_ref()],&id).0;
   let mut t=test_program(id);
   t.add_account(state,Account{lamports:10_000_000,data:n.to_le_bytes().to_vec(),owner:id,executable:false,rent_epoch:0});
   t.add_account(w.pubkey(),Account{lamports:10_000_000,data:vec![],owner:system_program::id(),executable:false,rent_epoch:0});
   if dup {let mut data=w.pubkey().to_bytes().to_vec();data.extend_from_slice(&1u16.to_le_bytes());t.add_account(receipt,Account{lamports:10_000_000,data,owner:id,executable:false,rent_epoch:0});}
   let c=t.start_with_context().await;
   let mut clock:Clock=c.banks_client.get_sysvar().await.unwrap();clock.unix_timestamp=now;c.set_sysvar(&clock);
   let hash=c.banks_client.get_latest_blockhash().await.unwrap();
   let tx=Transaction::new_signed_with_payer(&[claim(id,c.payer.pubkey(),w.pubkey())],Some(&c.payer.pubkey()),&[&c.payer,&w],hash);
   let result=c.banks_client.process_transaction(tx).await;
   if err==0 {assert!(result.is_ok(),"{line}: {result:?}");} else {
      let msg=format!("{:?}",result.unwrap_err());
      assert!(msg.contains(&format!("Custom({err})")),"{line}: {msg}");
   }
   assert_eq!(c.banks_client.get_account(state).await.unwrap().unwrap().data,next.to_le_bytes(),"{line}");
   let r=c.banks_client.get_account(receipt).await.unwrap();
   assert_eq!(r.is_some(),dup||err==0,"{line}");
   if err==0 {let r=r.unwrap();assert_eq!(r.owner,id);assert_eq!(&r.data[..32],w.pubkey().as_ref());assert_eq!(&r.data[32..],&next.to_le_bytes());}
   seen+=1;
 }
 assert_eq!(seen,24);
}
