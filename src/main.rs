fn main() {
    println!("Nexora — distributed storage, built with Rust.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn hello_world_message_is_stable() {
        let message = "Nexora — distributed storage, built with Rust.";
        assert!(message.starts_with("Nexora"));
    }
}
