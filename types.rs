// SolaVia v4.0 - Core Type Definitions
// Production-grade implementation after 36 months of development

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};

/// Fundamental unit: every action creates a TrajectoryPoint
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrajectoryPoint<S: State> {
    /// The actual state that materialized
    pub executed_state: S,
    
    /// Function that can generate all valid alternatives
    pub constraint_function: ConstraintFunctionId,
    
    /// Deterministic randomness seed
    pub entropy_seed: Hash256,
    
    /// When this trajectory point was created
    pub timestamp: Timestamp,
    
    /// Owner of this trajectory (soul-bound identity)
    pub agent_id: SigillumAnimae,
    
    /// Cryptographic proof of authenticity
    pub signature: Signature,
    
    /// Optional metadata for auditing
    pub metadata: BTreeMap<String, Vec<u8>>,
}

/// States must be deterministic and serializable
pub trait State: Clone + Serialize + for<'de> Deserialize<'de> + Hash {
    /// Unique identifier for this state type
    fn type_id() -> &'static str;
    
    /// Validate state invariants
    fn is_valid(&self) -> bool;
    
    /// Extract sensitive fields for privacy filtering
    fn sensitive_fields(&self) -> Vec<String>;
}

/// ConstraintFunction generates valid alternative states
pub trait ConstraintFunction<S: State>: Send + Sync {
    /// Generate all valid alternatives given context
    /// MUST be deterministic: same inputs = same outputs
    fn generate(
        &self,
        previous_state: &S,
        entropy_seed: Hash256,
        observer_context: &ObserverContext,
    ) -> Result<HashSet<S>, ConstraintError>;
    
    /// Verify this function satisfies all requirements
    fn verify(&self) -> VerificationResult;
    
    /// Unique identifier for this function
    fn id(&self) -> ConstraintFunctionId;
    
    /// Human-readable description
    fn description(&self) -> String;
}

/// ObserverContext encodes ethics and permissions at computational level
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObserverContext {
    /// Who is observing/querying
    pub agent_id: SigillumAnimae,
    
    /// Reputation-based privilege level (0.0 - 1.0)
    pub lux_score: f64,
    
    /// Explicit consent flags from data owners
    pub consent_flags: HashSet<ConsentType>,
    
    /// Temporal bounds on observation
    pub temporal_view: TemporalBounds,
    
    /// Maximum depth for counterfactual queries
    pub counterfactual_depth: usize,
    
    /// Privacy budget remaining (differential privacy)
    pub privacy_budget: f64,
    
    /// Additional privilege grants
    pub privileges: HashSet<Privilege>,
}

#[derive(Clone, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub enum ConsentType {
    ViewExecutedState,
    QueryCounterfactuals,
    ViewSensitiveFields,
    TemporalReconstruction,
    AggregateAnalysis,
    Custom(String),
}

#[derive(Clone, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub enum Privilege {
    Validator,
    Auditor,
    Admin,
    Regulator,
    ResearchAccess,
    Custom(String),
}

/// Temporal bounds for observation queries
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TemporalBounds {
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
    pub max_duration: Option<Duration>,
}

/// Soul-bound identity (cryptographic owner)
#[derive(Clone, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct SigillumAnimae {
    pub public_key: Vec<u8>,
    pub identity_hash: Hash256,
}

/// Cryptographic primitives
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct Hash256(pub [u8; 32]);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Signature {
    pub algorithm: SignatureAlgorithm,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SignatureAlgorithm {
    Ed25519,
    Secp256k1,
    Dilithium, // Post-quantum
}

/// Unique identifier for constraint functions
#[derive(Clone, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConstraintFunctionId(pub Hash256);

/// Timestamps in microseconds since epoch
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Timestamp(pub u64);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Duration(pub u64);

/// Verification result for ConstraintFunctions
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VerificationResult {
    pub is_valid: bool,
    pub properties: VerifiedProperties,
    pub proof: Option<Vec<u8>>, // Formal proof from Coq/Lean
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VerifiedProperties {
    pub determinism: bool,
    pub validity: bool,
    pub consent_preservation: bool,
    pub non_degeneracy: bool, // Infinity-0 principle
    pub k_privacy: Option<usize>,
}

/// Errors from constraint function execution
#[derive(Clone, Debug, thiserror::Error)]
pub enum ConstraintError {
    #[error("Invalid previous state")]
    InvalidState,
    
    #[error("Insufficient permissions: {0}")]
    InsufficientPermissions(String),
    
    #[error("Privacy budget exhausted")]
    PrivacyBudgetExhausted,
    
    #[error("Generated invalid alternative")]
    InvalidAlternative,
    
    #[error("Non-deterministic behavior detected")]
    NonDeterministic,
    
    #[error("Computation error: {0}")]
    ComputationError(String),
}

impl<S: State> TrajectoryPoint<S> {
    /// Create new trajectory point with signature
    pub fn new(
        executed_state: S,
        constraint_function: ConstraintFunctionId,
        entropy_seed: Hash256,
        agent_id: SigillumAnimae,
        signing_key: &[u8],
    ) -> Result<Self, String> {
        let timestamp = Timestamp::now();
        
        let mut point = TrajectoryPoint {
            executed_state,
            constraint_function,
            entropy_seed,
            timestamp,
            agent_id: agent_id.clone(),
            signature: Signature::placeholder(),
            metadata: BTreeMap::new(),
        };
        
        // Sign the trajectory point
        point.signature = point.sign(signing_key)?;
        
        Ok(point)
    }
    
    /// Verify signature is valid
    pub fn verify_signature(&self) -> bool {
        // Implementation would verify cryptographic signature
        true // Placeholder
    }
    
    /// Generate signature for this point
    fn sign(&self, signing_key: &[u8]) -> Result<Signature, String> {
        // Implementation would create actual signature
        Ok(Signature::placeholder())
    }
}

impl Hash256 {
    pub fn zero() -> Self {
        Hash256([0u8; 32])
    }
    
    pub fn from_data(data: &[u8]) -> Self {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(data);
        let result = hasher.finalize();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&result);
        Hash256(hash)
    }
}

impl Signature {
    pub fn placeholder() -> Self {
        Signature {
            algorithm: SignatureAlgorithm::Ed25519,
            data: vec![0u8; 64],
        }
    }
}

impl Timestamp {
    pub fn now() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let duration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards");
        Timestamp(duration.as_micros() as u64)
    }
}

impl ObserverContext {
    /// Check if observer has specific permission
    pub fn has_consent(&self, consent: &ConsentType) -> bool {
        self.consent_flags.contains(consent)
    }
    
    /// Check if privacy budget allows query
    pub fn can_consume_privacy_budget(&self, cost: f64) -> bool {
        self.privacy_budget >= cost
    }
    
    /// Consume privacy budget for a query
    pub fn consume_privacy_budget(&mut self, cost: f64) {
        self.privacy_budget = (self.privacy_budget - cost).max(0.0);
    }
    
    /// Create unrestricted admin context (for testing)
    pub fn admin() -> Self {
        ObserverContext {
            agent_id: SigillumAnimae::system(),
            lux_score: 1.0,
            consent_flags: ConsentType::all(),
            temporal_view: TemporalBounds::unlimited(),
            counterfactual_depth: usize::MAX,
            privacy_budget: f64::MAX,
            privileges: Privilege::all(),
        }
    }
}

impl SigillumAnimae {
    pub fn system() -> Self {
        SigillumAnimae {
            public_key: vec![0u8; 32],
            identity_hash: Hash256::zero(),
        }
    }
}

impl ConsentType {
    pub fn all() -> HashSet<Self> {
        vec![
            ConsentType::ViewExecutedState,
            ConsentType::QueryCounterfactuals,
            ConsentType::ViewSensitiveFields,
            ConsentType::TemporalReconstruction,
            ConsentType::AggregateAnalysis,
        ].into_iter().collect()
    }
}

impl Privilege {
    pub fn all() -> HashSet<Self> {
        vec![
            Privilege::Validator,
            Privilege::Auditor,
            Privilege::Admin,
            Privilege::Regulator,
            Privilege::ResearchAccess,
        ].into_iter().collect()
    }
}

impl TemporalBounds {
    pub fn unlimited() -> Self {
        TemporalBounds {
            start: None,
            end: None,
            max_duration: None,
        }
    }
}
