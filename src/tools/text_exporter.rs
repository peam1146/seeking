#[tokio::main]
async fn main() {
    let db = Database::new().await.unwrap();
    let transcripts = db.get_transcripts().await.unwrap();
    for transcript in transcripts.iter() {
        println!("{}: {}", transcript.username, transcript.text);
    }
}
