//Singleton Progression manager to manage the progression of the compiler through different stages
pub enum ProgressionStage {
    phase1,
    phase2,
    phase3,
}
pub struct ProgressionManager {
    pub current_stage: ProgressionStage,
}

impl ProgressionManager {
    pub fn new() -> Self {
        Self {
            current_stage: ProgressionStage::phase1,
        }
    }
}