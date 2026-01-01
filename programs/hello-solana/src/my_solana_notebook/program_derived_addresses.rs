//** PDAs ON SOLANA **//

// TODO : pda'ler nedir, ne ise yarar, nasıl oluşturulur, neden kullanılır gibi temel bilgiler ekle

use solana_nostd_sha256::hashv;
const PDA_MARKER: &[u8; 21] = b"ProgramDerivedAddress";
let pda = hashv(&[
    seed_data.as_ref(),    // Your custom seeds
    &[bump],               // Bump to ensure off-curve
    program_id.as_ref(),   // Program that owns this PDA
    PDA_MARKER,
]);