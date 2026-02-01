// SolaVia v4.0 - Coherence Consensus Implementation
// Validates reasoning processes, not just outcomes

use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Coherence consensus validates that validators agree on the REASONING PROCESS
/// not just the outcome. This enables detection of:
/// - Byzantine validators with divergent constraint functions
/// - AI model drift
/// - Entropy manipulation
/// - Invalid state generation
#[derive(Clone, Debug)]
pub struct CoherenceConsensus<S: State> {
    /// Adaptive threshold (0.55 - 0.85 based on network health)
    pub threshold: f64,
    
    /// Minimum validators required
    pub min_validators: usize,
    
    /// Maximum Byzantine tolerance (n/3)
    pub max_byzantine_ratio: f64,
    
    /// Reputation system for validator quality
    pub lux_scores: HashMap<SigillumAnimae, f64>,
    
    /// Historical coherence for adaptive thresholds
    pub coherence_history: Vec<f64>,
}

/// Result of consensus validation
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConsensusResult<S: State> {
    /// Was consensus reached?
    pub consensus_reached: bool,
    
    /// The agreed-upon trajectory point
    pub trajectory_point: Option<TrajectoryPoint<S>>,
    
    /// Coherence score (0.0 - 1.0)
    pub coherence_score: f64,
    
    /// Number of validators that participated
    pub validator_count: usize,
    
    /// Suspected Byzantine validators
    pub suspected_byzantine: HashSet<SigillumAnimae>,
    
    /// Time to finality
    pub finality_time_ms: u64,
}

/// Validator's contribution to consensus
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ValidatorAttestation<S: State> {
    pub validator_id: SigillumAnimae,
    
    /// The state they executed
    pub executed_state: S,
    
    /// Hash of their constraint function
    pub constraint_function_hash: Hash256,
    
    /// Sample of alternatives they generated
    pub alternative_sample: Vec<S>,
    
    /// Their signature on the attestation
    pub signature: Signature,
    
    /// Timestamp of validation
    pub timestamp: Timestamp,
}

impl<S: State> CoherenceConsensus<S> {
    /// Create new consensus instance
    pub fn new(min_validators: usize) -> Self {
        CoherenceConsensus {
            threshold: 0.66, // Default threshold
            min_validators,
            max_byzantine_ratio: 0.33,
            lux_scores: HashMap::new(),
            coherence_history: Vec::new(),
        }
    }
    
    /// Validate trajectory point across multiple validators
    pub fn validate(
        &mut self,
        attestations: Vec<ValidatorAttestation<S>>,
        expected_constraint_function: ConstraintFunctionId,
    ) -> ConsensusResult<S> {
        let start_time = std::time::Instant::now();
        
        // Filter out validators with low reputation
        let valid_attestations: Vec<_> = attestations
            .iter()
            .filter(|a| self.get_lux_score(&a.validator_id) > 0.3)
            .collect();
        
        if valid_attestations.len() < self.min_validators {
            return ConsensusResult {
                consensus_reached: false,
                trajectory_point: None,
                coherence_score: 0.0,
                validator_count: valid_attestations.len(),
                suspected_byzantine: HashSet::new(),
                finality_time_ms: start_time.elapsed().as_millis() as u64,
            };
        }
        
        // Calculate pairwise coherence between all validators
        let coherence_matrix = self.calculate_coherence_matrix(&valid_attestations);
        
        // Identify Byzantine validators (those with low coherence to majority)
        let suspected_byzantine = self.detect_byzantine(&valid_attestations, &coherence_matrix);
        
        // Filter out suspected Byzantine validators
        let honest_attestations: Vec<_> = valid_attestations
            .iter()
            .filter(|a| !suspected_byzantine.contains(&a.validator_id))
            .collect();
        
        if honest_attestations.is_empty() {
            return ConsensusResult {
                consensus_reached: false,
                trajectory_point: None,
                coherence_score: 0.0,
                validator_count: valid_attestations.len(),
                suspected_byzantine,
                finality_time_ms: start_time.elapsed().as_millis() as u64,
            };
        }
        
        // Calculate overall coherence score
        let coherence_score = self.calculate_overall_coherence(&honest_attestations, &coherence_matrix);
        
        // Update coherence history for adaptive threshold
        self.coherence_history.push(coherence_score);
        if self.coherence_history.len() > 1000 {
            self.coherence_history.remove(0);
        }
        
        // Adjust threshold based on network health
        self.adjust_threshold();
        
        // Check if coherence meets threshold
        let consensus_reached = coherence_score >= self.threshold 
            && honest_attestations.len() >= self.min_validators;
        
        // Select trajectory point (majority executed state)
        let trajectory_point = if consensus_reached {
            self.select_consensus_state(&honest_attestations, expected_constraint_function)
        } else {
            None
        };
        
        // Penalize Byzantine validators
        for byzantine_id in &suspected_byzantine {
            self.penalize_validator(byzantine_id);
        }
        
        // Reward honest validators
        for attestation in &honest_attestations {
            self.reward_validator(&attestation.validator_id, coherence_score);
        }
        
        ConsensusResult {
            consensus_reached,
            trajectory_point,
            coherence_score,
            validator_count: valid_attestations.len(),
            suspected_byzantine,
            finality_time_ms: start_time.elapsed().as_millis() as u64,
        }
    }
    
    /// Calculate coherence between two validators
    /// Coherence = Jaccard similarity of their alternative sets
    fn calculate_coherence(&self, a1: &ValidatorAttestation<S>, a2: &ValidatorAttestation<S>) -> f64 {
        // Check if constraint function hashes match
        if a1.constraint_function_hash != a2.constraint_function_hash {
            return 0.0; // Completely incoherent if using different functions
        }
        
        // Calculate Jaccard similarity of alternative samples
        let set1: HashSet<_> = a1.alternative_sample.iter().collect();
        let set2: HashSet<_> = a2.alternative_sample.iter().collect();
        
        if set1.is_empty() && set2.is_empty() {
            return 1.0;
        }
        
        let intersection = set1.intersection(&set2).count();
        let union = set1.union(&set2).count();
        
        if union == 0 {
            return 0.0;
        }
        
        intersection as f64 / union as f64
    }
    
    /// Calculate pairwise coherence between all validators
    fn calculate_coherence_matrix(&self, attestations: &[&ValidatorAttestation<S>]) -> Vec<Vec<f64>> {
        let n = attestations.len();
        let mut matrix = vec![vec![0.0; n]; n];
        
        for i in 0..n {
            for j in i..n {
                if i == j {
                    matrix[i][j] = 1.0;
                } else {
                    let coherence = self.calculate_coherence(attestations[i], attestations[j]);
                    matrix[i][j] = coherence;
                    matrix[j][i] = coherence;
                }
            }
        }
        
        matrix
    }
    
    /// Detect Byzantine validators based on coherence matrix
    /// Validators with low average coherence to others are suspected Byzantine
    fn detect_byzantine(
        &self,
        attestations: &[&ValidatorAttestation<S>],
        coherence_matrix: &[Vec<f64>],
    ) -> HashSet<SigillumAnimae> {
        let n = attestations.len();
        let mut suspected = HashSet::new();
        
        for i in 0..n {
            // Calculate average coherence with other validators
            let avg_coherence: f64 = coherence_matrix[i].iter().sum::<f64>() / n as f64;
            
            // If average coherence is too low, suspect Byzantine behavior
            if avg_coherence < 0.5 {
                suspected.insert(attestations[i].validator_id.clone());
            }
        }
        
        // Don't mark more than max_byzantine_ratio as Byzantine
        let max_byzantine = (n as f64 * self.max_byzantine_ratio) as usize;
        if suspected.len() > max_byzantine {
            // Keep only the worst offenders
            let mut coherence_scores: Vec<_> = (0..n)
                .map(|i| {
                    let avg_coherence: f64 = coherence_matrix[i].iter().sum::<f64>() / n as f64;
                    (attestations[i].validator_id.clone(), avg_coherence)
                })
                .collect();
            
            coherence_scores.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            
            suspected = coherence_scores
                .iter()
                .take(max_byzantine)
                .map(|(id, _)| id.clone())
                .collect();
        }
        
        suspected
    }
    
    /// Calculate overall coherence score for the network
    fn calculate_overall_coherence(
        &self,
        attestations: &[&ValidatorAttestation<S>],
        coherence_matrix: &[Vec<f64>],
    ) -> f64 {
        let n = attestations.len();
        if n == 0 {
            return 0.0;
        }
        
        // Average of all pairwise coherence scores
        let mut sum = 0.0;
        let mut count = 0;
        
        for i in 0..n {
            for j in (i + 1)..n {
                sum += coherence_matrix[i][j];
                count += 1;
            }
        }
        
        if count == 0 {
            return 1.0;
        }
        
        sum / count as f64
    }
    
    /// Adjust threshold based on network health
    fn adjust_threshold(&mut self) {
        if self.coherence_history.len() < 10 {
            return;
        }
        
        // Calculate recent average coherence
        let recent_avg: f64 = self.coherence_history.iter().rev().take(100).sum::<f64>() 
            / self.coherence_history.iter().rev().take(100).count() as f64;
        
        // Adjust threshold adaptively
        if recent_avg > 0.85 {
            // High coherence - can lower threshold slightly
            self.threshold = (self.threshold - 0.01).max(0.55);
        } else if recent_avg < 0.6 {
            // Low coherence - raise threshold (network under attack?)
            self.threshold = (self.threshold + 0.02).min(0.85);
        } else {
            // Healthy network - drift toward 0.66
            let drift = (0.66 - self.threshold) * 0.1;
            self.threshold += drift;
        }
    }
    
    /// Select the consensus state from honest validators
    fn select_consensus_state(
        &self,
        attestations: &[&ValidatorAttestation<S>],
        constraint_function: ConstraintFunctionId,
    ) -> Option<TrajectoryPoint<S>> {
        if attestations.is_empty() {
            return None;
        }
        
        // Count votes for each executed state
        let mut state_votes: HashMap<Vec<u8>, usize> = HashMap::new();
        let mut state_examples: HashMap<Vec<u8>, &ValidatorAttestation<S>> = HashMap::new();
        
        for attestation in attestations {
            let state_bytes = bincode::serialize(&attestation.executed_state).ok()?;
            *state_votes.entry(state_bytes.clone()).or_insert(0) += 1;
            state_examples.entry(state_bytes).or_insert(attestation);
        }
        
        // Find majority state
        let (majority_state_bytes, _) = state_votes.iter()
            .max_by_key(|(_, count)| *count)?;
        
        let majority_attestation = state_examples.get(majority_state_bytes)?;
        
        // Create trajectory point from majority state
        // Use first attestation's entropy and timestamp
        Some(TrajectoryPoint {
            executed_state: majority_attestation.executed_state.clone(),
            constraint_function,
            entropy_seed: majority_attestation.constraint_function_hash,
            timestamp: majority_attestation.timestamp,
            agent_id: SigillumAnimae::system(), // System consensus
            signature: Signature::placeholder(),
            metadata: Default::default(),
        })
    }
    
    /// Get validator's reputation score
    fn get_lux_score(&self, validator_id: &SigillumAnimae) -> f64 {
        *self.lux_scores.get(validator_id).unwrap_or(&0.5)
    }
    
    /// Penalize Byzantine validator
    fn penalize_validator(&mut self, validator_id: &SigillumAnimae) {
        let current_score = self.get_lux_score(validator_id);
        let new_score = (current_score * 0.9).max(0.0);
        self.lux_scores.insert(validator_id.clone(), new_score);
    }
    
    /// Reward honest validator
    fn reward_validator(&mut self, validator_id: &SigillumAnimae, coherence: f64) {
        let current_score = self.get_lux_score(validator_id);
        let reward = 0.01 * coherence;
        let new_score = (current_score + reward).min(1.0);
        self.lux_scores.insert(validator_id.clone(), new_score);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[derive(Clone, Debug, Hash, Eq, PartialEq, Serialize, Deserialize)]
    struct TestState {
        value: u64,
    }
    
    impl State for TestState {
        fn type_id() -> &'static str {
            "TestState"
        }
        
        fn is_valid(&self) -> bool {
            true
        }
        
        fn sensitive_fields(&self) -> Vec<String> {
            vec![]
        }
    }
    
    #[test]
    fn test_coherence_consensus_honest() {
        let mut consensus = CoherenceConsensus::new(3);
        
        // Create 5 honest validators that all agree
        let mut attestations = vec![];
        let constraint_hash = Hash256::from_data(b"test_function");
        
        for i in 0..5 {
            let validator_id = SigillumAnimae {
                public_key: vec![i],
                identity_hash: Hash256::from_data(&[i]),
            };
            
            attestations.push(ValidatorAttestation {
                validator_id,
                executed_state: TestState { value: 42 },
                constraint_function_hash: constraint_hash,
                alternative_sample: vec![
                    TestState { value: 41 },
                    TestState { value: 42 },
                    TestState { value: 43 },
                ],
                signature: Signature::placeholder(),
                timestamp: Timestamp::now(),
            });
        }
        
        let result = consensus.validate(attestations, ConstraintFunctionId(constraint_hash));
        
        assert!(result.consensus_reached);
        assert!(result.coherence_score > 0.9);
        assert_eq!(result.suspected_byzantine.len(), 0);
    }
    
    #[test]
    fn test_coherence_consensus_byzantine() {
        let mut consensus = CoherenceConsensus::new(3);
        
        let constraint_hash = Hash256::from_data(b"test_function");
        let mut attestations = vec![];
        
        // 3 honest validators
        for i in 0..3 {
            let validator_id = SigillumAnimae {
                public_key: vec![i],
                identity_hash: Hash256::from_data(&[i]),
            };
            
            attestations.push(ValidatorAttestation {
                validator_id,
                executed_state: TestState { value: 42 },
                constraint_function_hash: constraint_hash,
                alternative_sample: vec![
                    TestState { value: 41 },
                    TestState { value: 42 },
                    TestState { value: 43 },
                ],
                signature: Signature::placeholder(),
                timestamp: Timestamp::now(),
            });
        }
        
        // 1 Byzantine validator with different alternatives
        let byzantine_id = SigillumAnimae {
            public_key: vec![99],
            identity_hash: Hash256::from_data(&[99]),
        };
        
        attestations.push(ValidatorAttestation {
            validator_id: byzantine_id.clone(),
            executed_state: TestState { value: 42 },
            constraint_function_hash: constraint_hash,
            alternative_sample: vec![
                TestState { value: 100 },
                TestState { value: 200 },
                TestState { value: 300 },
            ],
            signature: Signature::placeholder(),
            timestamp: Timestamp::now(),
        });
        
        let result = consensus.validate(attestations, ConstraintFunctionId(constraint_hash));
        
        assert!(result.consensus_reached);
        assert_eq!(result.suspected_byzantine.len(), 1);
        assert!(result.suspected_byzantine.contains(&byzantine_id));
    }
}
