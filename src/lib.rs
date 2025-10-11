#![cfg_attr(target_arch = "bpf", no_std)]
use pinocchio::{
    ProgramResult, account_info::AccountInfo, log::sol_log, msg, no_allocator, nostd_panic_handler, program_entrypoint, program_error::ProgramError, pubkey::Pubkey
};

pub mod state;
pub mod instructions;
pub use instructions::*;
use pinocchio_pubkey::declare_id;

// use crate::utils::deserialize;

program_entrypoint!(process_instruction);

no_allocator!();
nostd_panic_handler!();

declare_id!("22222222222222222222222222222222222222222222");

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Upstream Pinocchio Escrow");
    let (discriminator, data) = instruction_data.split_first().ok_or(ProgramError::InvalidInstructionData)?;
    match discriminator {
        0 => Make::try_from((accounts, data))?.execute(),
        _ => Err(ProgramError::InvalidInstructionData)
    }
}

#[cfg(test)]
mod tests {
    use mollusk_svm::{Mollusk, program::keyed_account_for_system_program, result::Check};
    use mollusk_svm_programs_token::{associated_token, token};
    use solana_account::Account;
    use solana_address::Address;
    use solana_instruction::{AccountMeta, Instruction};
    use solana_program_pack::Pack;

    #[test]
    pub fn make() {
        let mut mollusk = Mollusk::new(&[2u8;32].into(), "target/bpfel-unknown-none/release/libupstream_pinocchio_escrow");

        let maker = Address::new_unique();
        let mint_a = Address::new_unique();
        let mint_b = Address::new_unique();

        let mint_a_data = spl_token_interface::state::Mint {
            mint_authority: None.into(),
            supply: 1_000_000_000_000_000,
            decimals: 6,
            is_initialized: true,
            freeze_authority: None.into()
        };

        let mint_b_data = spl_token_interface::state::Mint {
            mint_authority: None.into(),
            supply: 1_000_000_000_000_000,
            decimals: 6,
            is_initialized: true,
            freeze_authority: None.into(),
        };

        let maker_token_a_data = spl_token_interface::state::Account {
            mint: mint_a.to_bytes().into(),
            owner: maker.to_bytes().into(),
            amount: 100_000_000,
            delegate: None.into(),
            state: spl_token_interface::state::AccountState::Initialized,
            is_native: None.into(),
            delegated_amount: 0,
            close_authority: None.into(),
        };

        let (maker_token_a, maker_token_a_account) = associated_token::create_account_for_associated_token_account(maker_token_a_data);

        let mut mint_a_data_bytes = vec![0u8;82];
        let mut mint_b_data_bytes = vec![0u8;82];

        mint_a_data.pack_into_slice(&mut mint_a_data_bytes);
        mint_b_data.pack_into_slice(&mut mint_b_data_bytes);

        let maker_account = Account::new(10_000_000_000, 0, &Address::default());
        let mint_a_account = Account::new_data(mollusk.sysvars.rent.minimum_balance(spl_token_interface::state::Mint::LEN), &mint_a_data_bytes, &token::ID).unwrap();
        let mint_b_account = Account::new_data(mollusk.sysvars.rent.minimum_balance(spl_token_interface::state::Mint::LEN), &mint_b_data_bytes, &token::ID).unwrap();
        
        let (system_program, system_program_account) = keyed_account_for_system_program();
        let (token_program, token_program_account) = token::keyed_account();
        let (associated_token_program, associated_token_program_account) = associated_token::keyed_account();

        let seeds: &[&[u8]] = &[b"escrow".as_ref(), maker.as_ref(), mint_a.as_ref(), mint_b.as_ref()];
        let escrow = Address::find_program_address(seeds, &crate::ID.into()).0;
        let escrow_account = Account::default();

        let vault = associated_token::create_account_for_associated_token_account(maker_token_a_data).0;
        let vault_account = Account::default();

        token::add_program(&mut mollusk);
        associated_token::add_program(&mut mollusk);

        mollusk.process_and_validate_instruction(&Instruction {
            program_id: [2u8;32].into(),
            accounts: vec![
                AccountMeta::new(maker, true),
                AccountMeta::new_readonly(mint_a, false),
                AccountMeta::new_readonly(mint_b, false),
                AccountMeta::new(maker_token_a, false),
                AccountMeta::new(escrow, false),
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(token_program, false),
                AccountMeta::new_readonly(associated_token_program, false),
                AccountMeta::new_readonly(system_program, false),
            ],
            data: vec![0, 13, 37, 0, 0, 0, 0, 0, 0, 13, 37, 0, 0, 0, 0, 0, 0]
        }, &vec![
            (maker, maker_account),
            (mint_a, mint_a_account),
            (mint_b, mint_b_account),
            (maker_token_a, maker_token_a_account),
            (escrow, escrow_account),
            (vault, vault_account),
            (token_program, token_program_account),
            (associated_token_program, associated_token_program_account),
            (system_program, system_program_account),
        ], &[
            Check::success()
        ]);
    }
}