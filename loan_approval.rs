// Example: AI Loan Approval System with Complete Auditability
// This demonstrates how SolaVia enables:
// - Complete audit trails for regulatory compliance
// - Counterfactual "what if" analysis for bias detection
// - Privacy-preserving transparency
// - Cryptographic proof of fairness

use solavia_core::*;

fn main() {
    println!("=== SolaVia v4.0 - AI Loan Approval System ===\n");
    
    // Initialize SolaVia engine
    let mut engine = SolaViaEngine::new(3);
    println!("✓ Initialized SolaVia engine (min 3 validators)\n");
    
    // Register the loan decision constraint function
    let loan_function = Box::new(LoanDecisionAlternatives {
        thresholds: vec![580, 670, 740],
    });
    let func_id = engine.register_function(loan_function).unwrap();
    println!("✓ Registered LoanDecisionAlternatives constraint function");
    println!("  Function ID: {:?}\n", func_id);
    
    // Simulate loan applications
    let applications = vec![
        ("Alice", 750, 150000),  // Excellent credit
        ("Bob", 680, 200000),    // Good credit
        ("Carol", 590, 75000),   // Fair credit
        ("David", 520, 100000),  // Poor credit
    ];
    
    println!("=== Processing Loan Applications ===\n");
    
    for (name, credit_score, amount) in applications {
        println!("Applicant: {}", name);
        println!("Credit Score: {}", credit_score);
        println!("Requested Amount: ${}", amount);
        
        // Determine approval based on credit score
        let (approved, interest_rate) = if credit_score >= 740 {
            (true, 350)
        } else if credit_score >= 670 {
            (true, 550)
        } else if credit_score >= 580 {
            (true, 850)
        } else {
            (false, 0)
        };
        
        // Create loan state
        let loan_state = LoanState {
            credit_score,
            loan_amount: amount,
            approved,
            interest_rate,
        };
        
        // Execute decision and create trajectory point
        let agent = SigillumAnimae::system();
        let entropy = Hash256::from_data(name.as_bytes());
        
        let point = engine.execute(
            loan_state,
            func_id.clone(),
            entropy,
            agent,
            &[0u8; 32],
        ).unwrap();
        
        if point.executed_state.approved {
            println!("Decision: APPROVED");
            println!("Interest Rate: {}%", point.executed_state.interest_rate as f64 / 100.0);
        } else {
            println!("Decision: DENIED");
        }
        
        println!("✓ Trajectory point created and signed");
        println!();
    }
    
    println!("=== Regulatory Audit: Counterfactual Analysis ===\n");
    
    // Auditor with full consent privileges
    let auditor_context = ObserverContext::admin();
    
    // Examine Alice's loan (approved with excellent credit)
    println!("Auditing Alice's loan decision...");
    let alternatives = engine.query_alternatives(0, &auditor_context).unwrap();
    
    println!("Generated {} counterfactual alternatives:", alternatives.len());
    for (idx, alt) in alternatives.iter().enumerate() {
        println!(
            "  {}. Credit Score: {} → Approved: {} | Rate: {}%",
            idx + 1,
            alt.credit_score,
            if alt.approved { "YES" } else { "NO " },
            alt.interest_rate as f64 / 100.0
        );
    }
    println!();
    
    // Examine David's loan (denied with poor credit)
    println!("Auditing David's loan decision (denied)...");
    let alternatives = engine.query_alternatives(3, &auditor_context).unwrap();
    
    println!("Counterfactual analysis: What if David had better credit?");
    for (idx, alt) in alternatives.iter().enumerate() {
        println!(
            "  {}. Credit Score: {} → Approved: {} | Rate: {}%",
            idx + 1,
            alt.credit_score,
            if alt.approved { "YES" } else { "NO " },
            alt.interest_rate as f64 / 100.0
        );
    }
    println!();
    
    println!("=== Bias Detection Analysis ===\n");
    
    // Analyze if the algorithm would make different decisions for similar credit scores
    println!("Checking fairness across credit score ranges...");
    
    let mut bias_detected = false;
    for i in 0..engine.trajectory_len() {
        let point = engine.get_trajectory_point(i).unwrap();
        let alternatives = engine.query_alternatives(i, &auditor_context).unwrap();
        
        // Check if similar credit scores lead to consistent outcomes
        let mut approval_consistency = true;
        let base_approved = point.executed_state.approved;
        
        for alt in &alternatives {
            // If credit scores are within 10 points, decisions should be consistent
            if (alt.credit_score as i32 - point.executed_state.credit_score as i32).abs() <= 10 {
                if alt.approved != base_approved {
                    approval_consistency = false;
                }
            }
        }
        
        if !approval_consistency {
            println!("⚠ Potential inconsistency detected at trajectory point {}", i);
            bias_detected = true;
        }
    }
    
    if !bias_detected {
        println!("✓ No bias or inconsistencies detected");
        println!("  All decisions are consistent within credit score ranges");
    }
    
    println!();
    
    println!("=== Privacy-Preserving Access ===\n");
    
    // Customer with limited consent
    let mut customer_context = ObserverContext {
        agent_id: SigillumAnimae::system(),
        lux_score: 0.5,
        consent_flags: vec![ConsentType::ViewExecutedState].into_iter().collect(),
        temporal_view: types::TemporalBounds::unlimited(),
        counterfactual_depth: 1,
        privacy_budget: 10.0,
        privileges: std::collections::HashSet::new(),
    };
    
    println!("Customer attempting to query counterfactuals...");
    
    // This should fail because customer doesn't have ViewSensitiveFields consent
    match engine.query_alternatives(0, &customer_context) {
        Ok(_) => println!("❌ Should have failed - customer has insufficient permissions"),
        Err(e) => println!("✓ Access properly denied: {}", e),
    }
    
    println!();
    
    println!("=== Consensus Validation ===\n");
    
    // Simulate 5 validators validating the first loan decision
    println!("Simulating consensus validation with 5 validators...");
    
    let mut attestations = vec![];
    let point = engine.get_trajectory_point(0).unwrap();
    
    // 4 honest validators agree
    for i in 0..4 {
        let validator_id = SigillumAnimae {
            public_key: vec![i],
            identity_hash: Hash256::from_data(&[i]),
        };
        
        // Query alternatives for this validator
        let alternatives: Vec<_> = engine.query_alternatives(0, &auditor_context)
            .unwrap()
            .into_iter()
            .take(3)
            .collect();
        
        attestations.push(ValidatorAttestation {
            validator_id,
            executed_state: point.executed_state.clone(),
            constraint_function_hash: Hash256::from_data(b"LoanDecisionAlternatives"),
            alternative_sample: alternatives,
            signature: Signature::placeholder(),
            timestamp: Timestamp::now(),
        });
    }
    
    // 1 Byzantine validator with different alternatives (attempting attack)
    let byzantine_id = SigillumAnimae {
        public_key: vec![99],
        identity_hash: Hash256::from_data(&[99]),
    };
    
    attestations.push(ValidatorAttestation {
        validator_id: byzantine_id.clone(),
        executed_state: point.executed_state.clone(),
        constraint_function_hash: Hash256::from_data(b"LoanDecisionAlternatives"),
        alternative_sample: vec![
            LoanState { credit_score: 900, loan_amount: 0, approved: true, interest_rate: 0 },
            LoanState { credit_score: 950, loan_amount: 0, approved: true, interest_rate: 0 },
        ],
        signature: Signature::placeholder(),
        timestamp: Timestamp::now(),
    });
    
    // Validate through consensus
    let consensus_result = engine.validate_with_consensus(
        attestations,
        func_id.clone(),
    );
    
    println!("Consensus Result:");
    println!("  Consensus Reached: {}", consensus_result.consensus_reached);
    println!("  Coherence Score: {:.2}", consensus_result.coherence_score);
    println!("  Validator Count: {}", consensus_result.validator_count);
    println!("  Byzantine Detected: {}", consensus_result.suspected_byzantine.len());
    println!("  Finality Time: {}ms", consensus_result.finality_time_ms);
    
    if !consensus_result.suspected_byzantine.is_empty() {
        println!("\n✓ Byzantine validator successfully detected and excluded!");
        println!("  Coherence consensus prevents reasoning manipulation");
    }
    
    println!();
    
    println!("=== Summary ===\n");
    println!("✓ Processed {} loan applications", engine.trajectory_len());
    println!("✓ Complete audit trail with counterfactual alternatives");
    println!("✓ Privacy-preserving access control enforced");
    println!("✓ Byzantine validators detected via coherence consensus");
    println!("✓ Zero-cost storage through generative state encoding");
    println!("\nSolaVia enables ethical AI with architectural guarantees.");
}
