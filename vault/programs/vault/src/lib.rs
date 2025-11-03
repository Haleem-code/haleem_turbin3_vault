#![allow(unexpected_cfgs)]
#![allow(deprecated)]


use anchor_lang::{prelude::*, system_program::{Transfer, transfer}};

declare_id!("2ZcYLdg32P1bZDiZvgo26JHtTek4xj27PEdjM64dDaJC");

#[program]
pub mod vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
       ctx.accounts.initialize(ctx.bumps)?;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.deposit(amount)?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        ctx.accounts.withdraw(amount)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account   
    (    init,
         payer = user, 
         seeds = [b"vault-state", user.key().as_ref()],
         bump,
         space = 8 + VaultState::INIT_SPACE //8bytes for anchor discriminator + space for VaultState
    )]

    pub vault_state: Account<'info, VaultState>,
    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump,
    )]

    pub vault: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

impl<'info>Initialize<'info> {
    pub fn initialize(&mut self, bumps:InitializeBumps) -> Result<()> {
      let rent_exempt:u64=Rent::get()?.minimum_balance(self.vault.data_len());

      let cpi_program:AccountInfo<'_>=self.system_program.to_account_info();

      let cpi_accounts:Transfer<'_> =Transfer{
          from:self.user.to_account_info(),
          to:self.vault.to_account_info(),
    };
    
    let cpi_ctx:CpiContext<'_, '_, '_, '_, _>= CpiContext::new(cpi_program, cpi_accounts);

    transfer(cpi_ctx,rent_exempt)?;

    self.vault_state.vault_bump = bumps.vault;
    self.vault_state.state_bump = bumps.vault_state;
    self.vault_state.owner = self.user.key();
    self.vault_state.balance = 0;
    Ok(())
    }
}

#[derive(Accounts)]

pub struct Deposit<'info>{
    #[account(mut)]
    pub user:Signer<'info>,
    #[account(
        mut,
        seeds=[b"vault",vault_state.key().as_ref()],
        bump =vault_state.vault_bump,
        
    )]
    pub vault:SystemAccount<'info>,
    #[account(
        seeds=[b"vault-state",user.key().as_ref()],
        bump=vault_state.state_bump,
    )]

    pub vault_state: Account<'info, VaultState>,
    pub system_program:Program<'info, System>,

}

impl<'info>Deposit<'info>{
    pub fn deposit(&mut self,amount:u64)->Result<()>{
        let cpi_program:AccountInfo<'_>=self.system_program.to_account_info();

        let cpi_accounts:Transfer<'_>=Transfer{
            from:self.user.to_account_info(),
            to:self.vault.to_account_info(),
        };

        let cpi_ctx:CpiContext<'_, '_, '_, '_, _>=CpiContext::new(cpi_program,cpi_accounts);

        transfer(cpi_ctx, amount)?;

        self.vault_state.balance+=amount;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Withdraw<'info>{
    #[account(mut)]
    pub user:Signer<'info>,
    #[account(
        mut,
        seeds=[b"vault-state",user.key().as_ref()],
        bump=vault_state.state_bump,
    )]
    pub vault_state:Account<'info,VaultState>,
    #[account(
        mut,
        seeds=[b"vault",vault_state.key().as_ref()],
        bump=vault_state.vault_bump,
    )]
    pub vault:SystemAccount<'info>,
    pub system_program:Program<'info,System>,
}

impl<'info>Withdraw<'info>{
    pub fn withdraw(&mut self,amount:u64)->Result<()>{
        let cpi_program:AccountInfo<'_>=self.system_program.to_account_info();

        let cpi_accounts:Transfer<'_>=Transfer{
            from:self.vault.to_account_info(),
            to:self.user.to_account_info(),
        };

        let vault_state_key = self.vault_state.key();
        let seeds: &[&[&[u8]]] = &[&[
            b"vault".as_ref(),
            vault_state_key.as_ref(),
            &[self.vault_state.vault_bump],
        ]];

        let cpi_ctx:CpiContext<'_, '_, '_, '_, _>=CpiContext::new_with_signer(cpi_program,cpi_accounts,seeds);

        transfer(cpi_ctx, amount)?;

        self.vault_state.balance-=amount;

        Ok(())
    }
}   



#[account]
#[derive(InitSpace)]
pub struct VaultState {
    pub vault_bump: u8,
    pub state_bump: u8,
    pub owner: Pubkey,
    pub balance: u64,
}

// impl Space for VaultState {
//    const INIT_SPACE: usize = 8 + 1 + 1;
// }
