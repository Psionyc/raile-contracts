use anchor_lang::prelude::*;

// Declare the program ID
declare_id!("DEkbn1h5NNosc79LRySD8uxPGnQ8qg7YKnS79fmgJeAQ");

#[program]
pub mod contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn fund_property(ctx: Context<FundProperty>, property_id: u32, amount: u64) -> Result<()> {
        // Transfer SOL from payer to the property vault
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.payer.to_account_info(),
                    to: ctx.accounts.property_vault.to_account_info(),
                },
            ),
            amount,
        )?;

        Ok(())
    }

    pub fn withdraw_from_property(ctx: Context<WithdrawFromProperty>, property_id: u32, amount: u64) -> Result<()> {
        let property_vault = &mut ctx.accounts.property_vault;
        
        // Transfer SOL from the property vault to the recipient
        **property_vault.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.recipient.to_account_info().try_borrow_mut_lamports()? += amount;

        Ok(())
    }

    pub fn purchase_property(ctx: Context<PurchaseProperty>, property_id: u32, amount: u64) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

#[derive(Accounts)]
#[instruction(property_id: u32)]
pub struct FundProperty<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + 4 + 1, // discriminator + property_id + bump
        seeds = [b"property_vault", property_id.to_le_bytes().as_ref()],
        bump
    )]
    pub property_vault: Account<'info, PropertyVault>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(property_id: u32)]
pub struct WithdrawFromProperty<'info> {
    #[account(mut)]
    pub recipient: Signer<'info>,

    #[account(
        mut,
        seeds = [b"property_vault", property_id.to_le_bytes().as_ref()],
        bump
    )]
    pub property_vault: Account<'info, PropertyVault>,
}

#[derive(Accounts)]
pub struct PurchaseProperty {
    
}

#[account]
pub struct PropertyVault {
    pub property_id: u32,
    pub bump: u8,
}
