#![cfg_attr(target_arch = "bpf", no_std)]
use pinocchio::{
    ProgramResult, account_info::AccountInfo, no_allocator, nostd_panic_handler,
    program_entrypoint, program_error::ProgramError, pubkey::Pubkey,
};

#[cfg(test)]
mod tests;
pub mod constants;
pub mod instructions;
pub mod state;
pub use instructions::*;
use pinocchio_pubkey::declare_id;

program_entrypoint!(process_instruction);

no_allocator!();
nostd_panic_handler!();

declare_id!("22222222222222222222222222222222222222222222");

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let (discriminator, data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;
    match discriminator {
        0 => Make::try_from((accounts, data))?.execute(),
        // 1 => Take::try_from((accounts, data))?.execute(),
        // 2 => Refund::try_from((accounts, data))?.execute(),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}