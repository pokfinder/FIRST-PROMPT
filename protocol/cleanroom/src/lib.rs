//! Candidate implementation. Preserve the legacy instruction and account ABI.
use pinocchio::{
    account_info::AccountInfo,
    entrypoint,
    instruction::{Seed, Signer},
    program_error::ProgramError,
    pubkey::{try_find_program_address, Pubkey},
    sysvars::{clock::Clock, rent::Rent, Sysvar},
    ProgramResult,
};
use pinocchio_system::{
    instructions::{Allocate, Assign, Transfer},
    ID as SYSTEM_ID,
};

entrypoint!(process);
const CAP: u16 = 2027;
const OPEN: i64 = 1798779600;

pub fn process(id: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    let payer = accounts.first().ok_or(ProgramError::NotEnoughAccountKeys)?;
    let state = accounts.get(1).ok_or(ProgramError::NotEnoughAccountKeys)?;
    let (expected, bump) =
        try_find_program_address(&[b"distribution"], id).ok_or(ProgramError::InvalidSeeds)?;
    if !payer.is_signer()
        || !payer.is_writable()
        || !state.is_writable()
        || state.key() != &expected
    {
        return Err(ProgramError::InvalidArgument);
    }
    match data {
        [0] => {
            let system = accounts.get(2).ok_or(ProgramError::NotEnoughAccountKeys)?;
            if system.key() != &SYSTEM_ID || !state.is_owned_by(&SYSTEM_ID) || state.data_len() != 0
            {
                return Err(ProgramError::InvalidArgument);
            }
            let bump_bytes = [bump];
            let seeds = [Seed::from(b"distribution"), Seed::from(&bump_bytes)];
            init_pda(id, payer, state, 2, &seeds)?;
            Ok(())
        }
        [1] => {
            let wallet = accounts.get(2).ok_or(ProgramError::NotEnoughAccountKeys)?;
            let receipt = accounts.get(3).ok_or(ProgramError::NotEnoughAccountKeys)?;
            let system = accounts.get(4).ok_or(ProgramError::NotEnoughAccountKeys)?;
            if !wallet.is_signer()
                || !receipt.is_writable()
                || system.key() != &SYSTEM_ID
                || !state.is_owned_by(id)
                || state.data_len() != 2
            {
                return Err(ProgramError::InvalidArgument);
            }
            if Clock::get()?.unix_timestamp < OPEN {
                return Err(ProgramError::Custom(1));
            }
            let (key, rb) = try_find_program_address(&[b"receipt", wallet.key()], id)
                .ok_or(ProgramError::InvalidSeeds)?;
            if receipt.key() != &key || !receipt.is_owned_by(&SYSTEM_ID) || receipt.data_len() != 0
            {
                return Err(ProgramError::Custom(2));
            }
            let n = {
                let d = state.try_borrow_data()?;
                u16::from_le_bytes([d[0], d[1]])
            };
            if n >= CAP {
                return Err(ProgramError::Custom(3));
            }
            let next = n + 1;
            let bump_bytes = [rb];
            let seeds = [
                Seed::from(b"receipt"),
                Seed::from(wallet.key()),
                Seed::from(&bump_bytes),
            ];
            init_pda(id, payer, receipt, 34, &seeds)?;
            {
                let mut d = receipt.try_borrow_mut_data()?;
                if d.len() != 34 {
                    return Err(ProgramError::InvalidAccountData);
                }
                d[..32].copy_from_slice(wallet.key());
                d[32..34].copy_from_slice(&next.to_le_bytes());
            }
            state
                .try_borrow_mut_data()?
                .copy_from_slice(&next.to_le_bytes());
            Ok(())
        }
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

fn init_pda(
    id: &Pubkey,
    payer: &AccountInfo,
    target: &AccountInfo,
    size: usize,
    seeds: &[Seed<'_>],
) -> ProgramResult {
    let missing = Rent::get()?
        .minimum_balance(size)
        .saturating_sub(target.lamports());
    if missing > 0 {
        Transfer {
            from: payer,
            to: target,
            lamports: missing,
        }
        .invoke()?;
    }
    let signer = Signer::from(seeds);
    let signers = [signer];
    Allocate {
        account: target,
        space: size as u64,
    }
    .invoke_signed(&signers)?;
    Assign {
        account: target,
        owner: id,
    }
    .invoke_signed(&signers)?;
    Ok(())
}
