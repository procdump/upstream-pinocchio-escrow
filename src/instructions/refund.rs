use pinocchio::{
    ProgramResult,
    account_info::AccountInfo,
    instruction::{Seed, Signer},
    log::sol_log,
    program_error::ProgramError,
};
use pinocchio_token::{instructions::{CloseAccount, Transfer}, state::TokenAccount};

use crate::{constants::ESCROW_SEED, state::EscrowAccount};

#[derive(Debug)]
pub struct RefundAccounts<'info> {
    maker: &'info AccountInfo,
    maker_token_a: &'info AccountInfo,
    escrow: &'info AccountInfo,
    vault: &'info AccountInfo,
    token_program: &'info AccountInfo,
    system_program: &'info AccountInfo,
}

impl<'info> TryFrom<&'info [AccountInfo]> for RefundAccounts<'info> {
    type Error = ProgramError;
    #[inline(always)]
    fn try_from(accounts: &'info [AccountInfo]) -> Result<Self, Self::Error> {
        let [
            maker,
            maker_token_a,
            escrow,
            vault,
            token_program,
            system_program,
        ] = accounts
        else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        // Account Checks
        if !maker.is_signer() {
            return Err(ProgramError::MissingRequiredSignature);
        }

        Ok(Self {
            maker,
            maker_token_a,
            escrow,
            vault,
            token_program,
            system_program,
        })
    }
}

pub struct Refund<'info> {
    accounts: RefundAccounts<'info>,
}

impl<'info> TryFrom<(&'info [AccountInfo], &'info [u8])> for Refund<'info> {
    type Error = ProgramError;
    #[inline(always)]
    fn try_from(ctx: (&'info [AccountInfo], &'info [u8])) -> Result<Self, Self::Error> {

        let accounts = RefundAccounts::try_from(ctx.0)?;

        if ctx.1.len().ne(&(core::mem::size_of::<u64>() * 2)) {
            return Err(ProgramError::InvalidInstructionData);
        }

        Ok(Self {
            accounts,
        })
    }
}

impl<'info> Refund<'info> {
    #[inline(always)]
    pub fn execute(&self) -> ProgramResult {
        sol_log("Refund invoked");
        
        let (mint_a, mint_b, bump) = {
            let escrow_account_ref = self.accounts.escrow.try_borrow_data()?;
            let escrow_account: &EscrowAccount = escrow_account_ref.as_ref().try_into()?;
            if self.accounts.maker.key().ne(&escrow_account.maker) {
                return Err(ProgramError::InvalidAccountData);
            }
            (
                escrow_account.mint_a,
                escrow_account.mint_b,
                escrow_account.bump
            )
        };

        let seeds = [
            Seed::from(ESCROW_SEED.as_ref()),
            Seed::from(self.accounts.maker.key().as_ref()),
            Seed::from(mint_a.as_ref()),
            Seed::from(mint_b.as_ref()),
            Seed::from(&bump),
        ];
        let signers: [Signer; 1] = [Signer::from(&seeds)];

        let amount = TokenAccount::from_account_info(self.accounts.vault)?.amount();

        // Deposit initial capital to vault
        Transfer {
            from: self.accounts.vault,
            to: self.accounts.maker_token_a,
            authority: self.accounts.escrow,
            amount
        }
        .invoke_signed(&signers)?;

        CloseAccount {
            account: self.accounts.vault,
            destination: self.accounts.maker,
            authority: self.accounts.escrow
        }.invoke_signed(&signers)?;

        Ok(())
    }
}
