use anchor_lang::prelude::*;

pub mod state;
pub mod events;
pub mod ix;

// Re-export account structs for #[program] macro
pub use ix::{InitializeMarket, InitializeParams, CloseMarket};
// Re-export hidden __client_accounts modules (pub(crate)) needed by #[program] macro
pub(crate) use ix::initialize_market::__client_accounts_initialize_market;
pub(crate) use ix::close_market::__client_accounts_close_market;

declare_id!("62rXFy9Cp9V773CeajjBHims3mDveDynF4UDHJqDY1F5");

#[program]
pub mod rustyfi {
    use super::*;

    pub fn initialize_market(
        ctx: Context<InitializeMarket>,
        params: InitializeParams,
    ) -> Result<()> {
        ix::initialize_market::initialize_market(ctx, params)
    }

    pub fn close_market(ctx: Context<CloseMarket>) -> Result<()> {
        ix::close_market::close_market(ctx)
    }
}
