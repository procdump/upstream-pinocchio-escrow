#[repr(C)]
pub struct MakeEscrow {
    maker: [u8; 32],
    mint_a: [u8; 32],
    mint_b: [u8; 32],
    receive: [u8; 8],
}