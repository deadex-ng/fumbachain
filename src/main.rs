use std::time::SystemTime;
use crypto_hash::{Algorithm, hex_digest};

#[derive(Debug)]
struct Block{
    index: u32,
    timestamp: u64,
    data: String,
    previous_hash: String,
    hash: String,
}

// Function to validate a block's integrity
fn is_block_valid(block: &Block, prevous_block: &Block) -> bool {
    block.index == prevous_block.index + 1 &&
    block.previous_hash == prevous_block.hash &&
    block.hash == calculate_hash(block.index, block.timestamp, &block.data, &block.previous_hash)
}
// Function to calculate the SHA256 hash of a block
fn calculate_hash(index: u32, timestamp: u64, data: &str, previous_hash: &str) -> String {
  let input = format!("{}{}{}{}", index, timestamp, data, previous_hash);
  hex_digest(Algorithm::SHA256, input.as_bytes())  
}

// Function to create a new block
fn create_block(index: u32, data: &str, prevous_block: &Block) -> Block {
    let timestamp = SystemTime::now()
    .duration_since(SystemTime::UNIX_EPOCH)
    .expect("Time went backwards")
    .as_secs();
    let previous_hash = prevous_block.hash.clone();
    let hash = calculate_hash(index, timestamp, data, &previous_hash);
    Block{
        index,
        timestamp,
        data: data.to_string(),
        previous_hash,
        hash,
    }
}
fn main() {
    // Create the genesis block
    let genesis_block = Block{
        index: 0,
        timestamp: SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs(),
        data: String::from("Genesis Block"),
        previous_hash: String::from("0"),
        hash: String::new()
    };

    // Create subsequent blocks
    let block1 = create_block(1,"Transaction Data 1", &genesis_block);
    let block2 = create_block(2,"Transaction Data 2", &block1);
    let block3 = create_block(3,"Transaction Data 2", &block2);
    
    // Validate blocks
    let is_block1_valid = is_block_valid(&block1, &genesis_block);
    let is_block2_valid = is_block_valid(&block2, &block1);
    let is_block3_valid = is_block_valid(&block3, &block2);
    
    // Print blocks and validation results
    println!("{:?}", genesis_block);
    println!("{:?}", block1);
    println!("{:?}", block2);
    println!("{:?}", block3);
    println!("Block 1 is valid: {}", is_block1_valid);
    println!("Block 2 is valid: {}", is_block2_valid);
    println!("Block 3 is valid: {}", is_block3_valid);            
}


// use std::time::{SystemTime, UNIX_EPOCH};

// fn main() {
//     // 1. Get the current system time
//     let now = SystemTime::now();
//     println!("Type: SystemTime");
//     dbg!(&now);
    
//     // 2. Calculate the duration since the Unix epoch
//     // This returns a `Result<Duration, SystemTimeError>`
//     let duration_result = now.duration_since(UNIX_EPOCH);
//     println!("\nType: Result<Duration, SystemTimeError>");
//     dbg!(&duration_result);

//     // 3. Unwrap the `Result` to get the `Duration`
//     // This will panic if an error occurs.
//     let duration = duration_result.expect("Time went backwards");
//     println!("\nType: Duration");
//     dbg!(&duration);

//     // 4. Get the total number of seconds from the duration
//     // This returns a `u64`
//     let timestamp_seconds = duration.as_secs();
//     println!("\nType: u64");
//     dbg!(&timestamp_seconds);

//     // The final result
//     let timestamp = timestamp_seconds;
//     println!("\nFinal timestamp: {}", timestamp);
// }
