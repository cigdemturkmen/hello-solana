//** TRANSACTIONS ON SOLANA **//

// A transaction is a signed instruction that changes the state of accounts on the Solana blockchain.
// can be multiple instructions in a single transaction. (executed all or none - atomicity)
// Transactions are limited to 1,232 bytes total
// execute sequentially in the order you specify within the transaction
// Every transaction incurs a base fee of 5,000 lamports per signature 
// prioritization fee can be added to incentivize validators to process your transaction faster.
// prioritization_fee = compute_unit_limit * compute_unit_price
// The account paying transaction fees must be owned by the System Program, ensuring it can properly authorize the payment.


Transaction {
    instructions: [
        // Instruction 1: Transfer SOL
        system_program::transfer(from_wallet, to_wallet, amount),
        
        // Instruction 2: Update user profile  
        my_program::update_profile(user_account, new_name),
        
        // Instruction 3: Log activity
        my_program::log_activity(activity_account, "transfer", amount),
    ],
    accounts: [from_wallet, to_wallet, user_account, activity_account] // Specific accounts each instruction will read from or write to
    signers: [user_keypair],  // Accounts that authorize the transaction
}