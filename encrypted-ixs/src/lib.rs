use arcis_imports::*;

#[encrypted]
mod circuits {
    use arcis_imports::*;
    pub struct Data {
        pub identity_id: u64,
        pub dob: u8,
        pub nationality_code: u8,
        pub govt_id_hash: u64,
        pub biometric_hash: u64,
        pub auth_level:u8,
    }
   

    #[instruction]
    pub fn share_data(
        receiver: Shared,
        input_ctxt: Enc<Shared, Data>,
    ) -> Enc<Shared, Data> {
        let input = input_ctxt.to_arcis();
        receiver.from_arcis(input)
    }
   

}