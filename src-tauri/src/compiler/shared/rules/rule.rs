//Set of global or progression rules that the compiler will follow when processing the source code. These rules can include syntax rules, semantic rules, optimization rules, and more. The Rule struct can be used to define and manage these rules in a structured way.

pub enum RuleType {
    Syntax,
    Semantic,
    Optimization,
    Linting,
    CodeGeneration,
}

pub enum RuleStage {
    Persistent,
    Progression,
}

pub struct AssemblyRule {
    pub name: String,
    pub description: String,
    pub severity: DiagnosticSeverity,
    pub rule_type: RuleType,
    pub stage: RuleStage,
}

impl AssemblyRule {
    pub fn new(
        name: String,
        description: String,
        severity: DiagnosticSeverity,
        rule_type: RuleType,
        stage: RuleStage,
    ) -> AssemblyRule {
        AssemblyRule {
            name,
            description,
            severity,
            rule_type,
            stage,
        }
    }
    
}
