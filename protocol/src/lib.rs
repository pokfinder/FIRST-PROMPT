//! Experimental native Solana program. Not audited or deployed.
use solana_account_info::{next_account_info, AccountInfo};
use solana_program_entrypoint::{entrypoint, ProgramResult};
#[cfg(target_os = "solana")]
use solana_cpi::invoke_signed;
#[cfg(not(target_os = "solana"))]
use solana_program::program::invoke_signed;
use solana_program_error::ProgramError;
use solana_pubkey::Pubkey;
use solana_clock::Clock;
use solana_rent::Rent;
use solana_sysvar::Sysvar;
use solana_system_interface::{instruction as system_instruction, program as system_program};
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
 if *system.key!=system_program::id() || state.owner!=&system_program::id() || state.data_len()!=0 {return Err(ProgramError::InvalidArgument)}
 init_pda(id,payer,state,system,2,&[b"distribution",&[bump]])?;
 Ok(())
 },
 [1] => {
 let wallet=next_account_info(it)?;
 let receipt=next_account_info(it)?;
 let system=next_account_info(it)?;
 if !wallet.is_signer || !receipt.is_writable || *system.key!=system_program::id() || state.owner!=id || state.data_len()!=2 {return Err(ProgramError::InvalidArgument)}
 if Clock::get()?.unix_timestamp<OPEN {return Err(ProgramError::Custom(1))}
 let (key,rb)=Pubkey::find_program_address(&[b"receipt",wallet.key.as_ref()],id);
 if *receipt.key!=key || receipt.owner!=&system_program::id() || receipt.data_len()!=0 {return Err(ProgramError::Custom(2))}
 let n={let d=state.try_borrow_data()?;u16::from_le_bytes([d[0],d[1]])};
 if n>=CAP {return Err(ProgramError::Custom(3))}
 let next=n+1;
 init_pda(id,payer,receipt,system,34,&[b"receipt",wallet.key.as_ref(),&[rb]])?;
 {let mut d=receipt.try_borrow_mut_data()?;if d.len()!=34 {return Err(ProgramError::InvalidAccountData)} d[..32].copy_from_slice(wallet.key.as_ref());d[32..34].copy_from_slice(&next.to_le_bytes());}
 state.try_borrow_mut_data()?.copy_from_slice(&next.to_le_bytes());
 Ok(())
 }, _=>Err(ProgramError::InvalidInstructionData)
 }
}

fn init_pda<'a>(id:&Pubkey,payer:&AccountInfo<'a>,target:&AccountInfo<'a>,system:&AccountInfo<'a>,size:usize,seeds:&[&[u8]])->ProgramResult {
 let missing=Rent::get()?.minimum_balance(size).saturating_sub(target.lamports());
 if missing>0 {invoke_signed(&system_instruction::transfer(payer.key,target.key,missing),&[payer.clone(),target.clone(),system.clone()],&[])?;}
 invoke_signed(&system_instruction::allocate(target.key,size as u64),&[target.clone(),system.clone()],&[seeds])?;
 invoke_signed(&system_instruction::assign(target.key,id),&[target.clone(),system.clone()],&[seeds])?;
 Ok(())
}
