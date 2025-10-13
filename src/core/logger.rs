use spdlog::LevelFilter;

pub fn initialize_logger() {
    // Global default logger level filter
    spdlog::default_logger().set_level_filter(LevelFilter::All);
    
    // Also print to stdout for debugging
    println!("Logger initialized - DEX Client starting...");
}

