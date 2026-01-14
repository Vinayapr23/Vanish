use anchor_lang::{prelude::*,};


#[derive(Accounts)]
pub struct StoreData<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
    #[account(
        init,
        payer = payer,
        space = 8 + Data::INIT_SPACE,
        seeds = [b"data", payer.key().as_ref()],
        bump,
    )]
    pub data: Account<'info, Data>,
}
#[account]
#[derive(InitSpace)]
pub struct Data {
    pub identity_id: [u8; 32],
    pub dob: [u8; 32],
    pub nationality_code: [u8; 32],
    pub govt_id_hash: [u8; 32],
    pub biometric_hash: [u8; 32],
    pub auth_level: [u8; 32],
}


#[event]
pub struct ReceivedDataEvent {
    pub nonce: [u8; 16],
    pub identity_id: [u8; 32],
    pub dob: [u8; 32],
    pub nationality_code: [u8; 32],
    pub govt_id_hash: [u8; 32],
    pub biometric_hash: [u8; 32],
    pub auth_level: [u8; 32],
}