// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
pub mod crawler;
pub mod detector;
pub mod models;
pub mod scanner;
pub mod schema;

pub use crawler::ProjectCrawler;
pub use detector::ProjectDetector;
pub use models::{ProjectArtifact, ProjectArtifactScanResult, ProjectMatch};
pub use scanner::ProjectArtifactScanner;
pub use schema::ProjectRule;
