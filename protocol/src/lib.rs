//! Experimental native Solana program. Not audited or deployed.
use solana_program::{account_info::{next_account_info,AccountInfo},entrypoint,entrypoint::ProgramResult,program::invoke_signed,program_error::ProgramError,pubkey::Pubkey,system_instruction,system_program,sysvar::{clock::Clock,rent::Rent,Sysvar}};
entrypoint!(process);
const CAP:u16=2027;
const OPEN:i64=1798779600;
pub fn process(id:&Pubkey, accounts:&[AccountInfo], data:&[u8])->ProgramResult {
 let it=&mut accounts.iter();
 let payer=next_account_info(it)?;
 let state=next_account_info(it)?;
 let (expected,bump)=Pubkey::find_program_address(&[b"distribution"],id);
 if !payer.is_signer || !payer.is_writable || !state.is_writable || *state.key!=expected {return Err(ProgramError::InvalidArgument)}
 match data {
 [0] => {
 let system=next_account_info(it)?;
 if *system.key!=system_program::id() || state.owner!=&system_program::id() || state.data_len()!=0 || state.lamports()!=0 {return Err(ProgramError::InvalidArgument)}
 invoke_signed(&system_instruction::create_account(payer.key,state.key,Rent::get()?.minimum_balance(2),2,id),&[payer.clone(),state.clone(),system.clone()],&[&[b"distribution",&[bump]]])?;
 Ok(())
 },
 [1] => {
 let wallet=next_account_info(it)?;
 let receipt=next_account_info(it)?;
 let system=next_account_info(it)?;
 if !wallet.is_signer || !receipt.is_writable || *system.key!=system_program::id() || state.owner!=id || state.data_len()!=2 {return Err(ProgramError::InvalidArgument)}
 if Clock::get()?.unix_timestamp<OPEN {return Err(ProgramError::Custom(1))}
 let (key,rb)=Pubkey::find_program_address(&[b"receipt",wallet.key.as_ref()],id);
 if *receipt.key!=key || receipt.owner!=&system_program::id() || receipt.data_len()!=0 || receipt.lamports()!=0 {return Err(ProgramError::Custom(2))}
 let n={let d=state.try_borrow_data()?;u16::from_le_bytes([d[0],d[1]])};
 if n>=CAP {return Err(ProgramError::Custom(3))}
 let next=n+1;
 invoke_signed(&system_instruction::create_account(payer.key,receipt.key,Rent::get()?.minimum_balance(34),34,id),&[payer.clone(),receipt.clone(),system.clone()],&[&[b"receipt",wallet.key.as_ref(),&[rb]]])?;
 {let mut d=receipt.try_borrow_mut_data()?;d[..32].copy_from_slice(wallet.key.as_ref());d[32..34].copy_from_slice(&next.to_le_bytes());}
 state.try_borrow_mut_data()?.copy_from_slice(&next.to_le_bytes());
 Ok(())
 }, _=>Err(ProgramError::InvalidInstructionData)
 }
}
