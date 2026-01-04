use::solana_sdk::signer::{keypair::Keypair,Signer};

#[tokio::main]

async fn main(){
    let keypair = Keypair::new();
    println!("Public key {}",keypair.pubkey());
}