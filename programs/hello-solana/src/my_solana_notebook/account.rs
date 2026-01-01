//** ACCOUNTS ON SOLANA **//

// Accounts are data containers that store information on the blockchain. Think of them as individual files in 
// a filesystem, where each file has specific properties and an owner who controls it.

// Account structure in Solana
pub struct Account {
    /// lamports in the account
    pub lamports: u64,
    /// data held in this account
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    pub data: Vec<u8>,
    /// the program that owns this account. If executable, the program that loads this account.
    pub owner: Pubkey,
    /// this account's data contains a loaded program (and is now read-only)
    pub executable: bool,
    /// the epoch at which this account will next owe rent
    pub rent_epoch: Epoch,
}

// Account Types
// System Accounts store lamports (the smallest unit of SOL) and is owned by the System Program. 
// These function as basic wallet accounts that users interact with directly for sending and receiving SOL.

// Token Accounts serve a specialized purpose, storing SPL token information, including ownership and token metadata.(Token Accounts are Data Accounts.)

// Data Accounts store application-specific information and are owned by custom programs(program accounts).
// These accounts hold your application's state and can be structured however you want.

// Program Accounts contain the executable code that runs on Solana( executable: true ) 

// Unlike traditional DB where you insert records, Solana accounts must be explicitly created and funded before use.
#[derive(BorshSerialize, BorshDeserialize)]
pub struct UserAccount {
    pub name: String,
    pub balance: u64,
    pub posts: Vec<u32>,
}

pub fn update_user_data(accounts: &[AccountInfo], new_name: String) -> ProgramResult {
    let user_account = &accounts[0];
    
    // Deserialize existing data
    let mut user_data = UserAccount::try_from_slice(&user_account.data.borrow())?;
    
    // Modify the data
    user_data.name = new_name;
    
    // Serialize back to account
    user_data.serialize(&mut &mut user_account.data.borrow_mut()[..])?;
    
    Ok(())
}

