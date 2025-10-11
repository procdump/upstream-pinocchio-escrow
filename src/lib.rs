#![cfg_attr(target_arch = "bpf", no_std)]
use pinocchio::{
    ProgramResult, account_info::AccountInfo, no_allocator, nostd_panic_handler, program_entrypoint, program_error::ProgramError, pubkey::Pubkey
};

pub mod utils;
pub mod state;
pub mod instructions;
pub use instructions::*;
use pinocchio_pubkey::declare_id;

use crate::utils::deserialize;

program_entrypoint!(process_instruction);

no_allocator!();
nostd_panic_handler!();

declare_id!("22222222222222222222222222222222222222222222");

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let (instruction, context) = deserialize(accounts, instruction_data)?;
    match instruction {
        EscrowInstruction::Make => Make::try_from(context)?.execute(),
        EscrowInstruction::Take => Make::try_from(context)?.execute(),
        EscrowInstruction::Refund => Make::try_from(context)?.execute(),
    }
}

#[cfg(test)]
mod tests {
    use mollusk_svm::{Mollusk, result::Check};
    use solana_instruction::Instruction;

    #[test]
    pub fn hello_world() {
        let mollusk = Mollusk::new(&[2u8;32].into(), "target/bpfel-unknown-none/release/libupstream_pinocchio_hello_world");
        mollusk.process_and_validate_instruction(&Instruction {
            program_id: [2u8;32].into(),
            accounts: vec![],
            data: vec![]
        }, &vec![], &[
            Check::success()
        ]);
    }
}