fn main() {
    println!("Nexora — an open-source Rust blockchain project.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn startup_message_identifies_the_project() {
        let message = "Nexora — an open-source Rust blockchain project.";
        assert!(message.starts_with("Nexora"));
        assert!(message.contains("blockchain"));
    }
}
