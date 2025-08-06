#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingStep {
    Welcome,
    ProfileSetup,
    JobPreferences,
    AISetup,
    FirebaseSetup,
    Complete,
}

impl OnboardingStep {
    pub fn next(&self) -> Self {
        match self {
            OnboardingStep::Welcome => OnboardingStep::ProfileSetup,
            OnboardingStep::ProfileSetup => OnboardingStep::JobPreferences,
            OnboardingStep::JobPreferences => OnboardingStep::AISetup,
            OnboardingStep::AISetup => OnboardingStep::FirebaseSetup,
            OnboardingStep::FirebaseSetup => OnboardingStep::Complete,
            OnboardingStep::Complete => OnboardingStep::Complete,
        }
    }
    
    pub fn prev(&self) -> Self {
        match self {
            OnboardingStep::Welcome => OnboardingStep::Welcome,
            OnboardingStep::ProfileSetup => OnboardingStep::Welcome,
            OnboardingStep::JobPreferences => OnboardingStep::ProfileSetup,
            OnboardingStep::AISetup => OnboardingStep::JobPreferences,
            OnboardingStep::FirebaseSetup => OnboardingStep::AISetup,
            OnboardingStep::Complete => OnboardingStep::FirebaseSetup,
        }
    }
}
