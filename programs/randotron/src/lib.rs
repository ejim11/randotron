use anchor_lang::prelude::*;
use solana_program::clock::Clock;

declare_id!("CSq5ftHVgLPkf36P36bdd97tcfHPxx22p6UyKFyty63A");

#[program]
pub mod randotron {
    use super::*;
    use std::cmp::Ordering;

    pub fn initialize(ctx: Context<AccountContext>) -> Result<()> {
        let guessing_account = &mut ctx.accounts.guessing_account;
        guessing_account.number = generate_number();
        Ok(())
    }

    pub fn guess(ctx: Context<AccountContext>, number: u32) -> Result<()> {
        let guessing_account = &ctx.accounts.guessing_account;
        let target = guessing_account.number;
        match number.cmp(&target) {
            Ordering::Less => { err!(MyError::NumberTooSmall) }
            Ordering::Greater => { err!(MyError::NumberTooLarge) }
            Ordering::Equal => { Ok(()) }
        }
    }
}

fn generate_number() -> u32 {
    let clock = Clock::get().expect("Failed to get clock");

    let last_digit = (clock.unix_timestamp % 10) as u8;

    let result = (last_digit + 1) as u32;

    result
}

#[derive(Accounts)]
pub struct AccountContext<'info> {
    #[account(
        init,
        // init_if_needed,
        space = 32,
        payer = payer,
        seeds = [b"guessing pda"],
        bump
    )]
    pub guessing_account: Account<'info, GuessingAccount>,

    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct GuessingAccount {
    pub number: u32,
}

#[error_code]
pub enum MyError {
    #[msg("Too small")]
    NumberTooSmall,
    #[msg("Too larget")]
    NumberTooLarge,
}
