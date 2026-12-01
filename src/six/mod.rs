// Re-export and build upon the core structures from your SIx repository
pub use six_core::{Axis, MatrixState, SpectrumNode};

pub struct FlareEngineMatrix {
    pub core_matrix: MatrixState,
    pub threshold: f64,
}

impl FlareEngineMatrix {
    pub fn new(threshold: f64) -> Self {
        Self {
            core_matrix: MatrixState::default(),
            threshold,
        }
    }

    /// Evaluates whether the SIx matrix state requires a zero-point flare reset
    pub fn check_flare_trigger(&self) -> bool {
        self.core_matrix.calculate_aggregate_load() >= self.threshold
    }
}
