use anchor_lang::prelude::*;
use arcium_anchor::prelude::*;
pub mod instructions;


const COMP_DEF_OFFSET_SHARE_DATA: u32 = comp_def_offset("share_data");

declare_id!("EoEKVJ8jqXm5nBXwXJWmHWh7cEaPcXF9yw2zGHwQh4Ka");

#[arcium_program]
pub mod vanish {
    use super::*;

    pub fn store_data(
        ctx: Context<StoreData>,
        identity_id: [u8; 32],
        dob: [u8; 32],
        nationality_code: [u8; 32],
        govt_id_hash: [u8; 32],
        biometric_hash: [u8; 32],
        auth_level: [u8; 32],
    ) -> Result<()> {
        let identity_data = &mut ctx.accounts.identity_data;
        identity_data.identity_id = identity_id;
        identity_data.dob = dob;
        identity_data.nationality_code = nationality_code;
        identity_data.govt_id_hash = govt_id_hash;
        identity_data.biometric_hash = biometric_hash;
        identity_data.auth_level = auth_level;

        Ok(())
    }
   
   }