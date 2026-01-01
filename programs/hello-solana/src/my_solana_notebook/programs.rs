//** PROGRAMS ON SOLANA **//

// They are accounts which are executable (containing the compiled binary code)
// you can intereact with them by sending transactions that invoke their instructions.
// programs can be updated if there is an upgrade authority. If not, they are immutable.

use solana_program::prelude::*;

#[derive(BorshSerialize, BorshDeserialize)]
pub struct User {
    pub name: String,
    pub created_at: i64,
}

pub fn create_user(
    accounts: &[AccountInfo],
    name: String,
) -> ProgramResult {
    let user_account = &accounts[0];
    
    let user = User {
        name,
        created_at: Clock::get()?.unix_timestamp,
    };
    
    user.serialize(&mut &mut user_account.data.borrow_mut()[..])?;
    Ok(())
}