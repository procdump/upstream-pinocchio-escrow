use pinocchio::{ProgramResult, account_info::AccountInfo, program_error::ProgramError};

use crate::EscrowInstruction;

pub struct Context<'info> {
    pub accounts: &'info [AccountInfo],
    pub data: &'info [u8]
}

pub fn deserialize<'info>(accounts: &'info [AccountInfo], data: &'info [u8]) -> Result<(EscrowInstruction, Context<'info>), ProgramError> {
    let (discriminator, data) = data.split_first().ok_or(ProgramError::InvalidInstructionData)?;
    let instruction = EscrowInstruction::try_from(discriminator)?;
    let context = Context { accounts, data };
    Ok((instruction, context))
}