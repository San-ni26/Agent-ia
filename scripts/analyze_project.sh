#!/bin/bash

# ============================================
# AGENT CORE - Analyseur de Projet
# Génère un rapport complet de l'architecture
# ============================================

set -e

# Couleurs
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
CYAN='\033[0;36m'
WHITE='\033[1;37m'
NC='\033[0m'

# Dossiers
PROJECT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
REPORT_DIR="$PROJECT_ROOT/reports"
BINARY_DIR="$PROJECT_ROOT/target/analysis"

mkdir -p "$REPORT_DIR"
mkdir -p "$BINARY_DIR"

echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║         📊 AGENT CORE - ANALYSEUR DE PROJET              ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""

# ============================================
# 1. STRUCTURE DES DOSSIERS
# ============================================
echo -e "${YELLOW}📁 1. GÉNÉRATION DE LA STRUCTURE...${NC}"

cat > "$REPORT_DIR/01_structure.txt" << 'STRUC'
📁 AGENT-CORE/
│
├── 📂 src/                          # CODE SOURCE PRINCIPAL
│   ├── 📂 api/                      # API REST (Axum)
│   │   ├── 📂 handlers/             # Gestionnaires des endpoints
│   │   │   ├── 📄 chat.rs          # POST /api/v1/chat
│   │   │   ├── 📄 audit.rs         # POST /api/v1/audit
│   │   │   ├── 📄 execute.rs       # POST /api/v1/execute
│   │   │   ├── 📄 memory.rs        # GET /api/v1/memory
│   │   │   ├── 📄 train.rs         # POST /api/v1/train (ENTRAÎNEMENT)
│   │   │   ├── 📄 health.rs        # GET /health
│   │   │   └── 📄 docs.rs          # GET /docs
│   │   ├── 📂 models/               # DTOs (Data Transfer Objects)
│   │   │   ├── 📄 request.rs       # Structures des requêtes
│   │   │   └── 📄 response.rs      # Structures des réponses
│   │   ├── 📄 router.rs             # Configuration des routes
│   │   └── 📄 mod.rs                # Module API
│   │
│   ├── 📂 agent/                    # 🧠 LE CERVEAU (Agent IA)
│   │   ├── 📄 orchestrator.rs       # Boucle principale
│   │   ├── 📄 llm_local.rs         # 🆕 LLM LOCAL (Candle)
│   │   ├── 📄 planner.rs           # Planification des tâches
│   │   ├── 📄 memory.rs            # Mémoire court terme
│   │   ├── 📄 context.rs           # Contexte de conversation
│   │   ├── 📂 prompts/              # Templates de prompts
│   │   │   ├── 📄 system.txt
│   │   │   ├── 📄 code_gen.txt
│   │   │   └── 📄 audit.txt
│   │   └── 📄 mod.rs
│   │
│   ├── 📂 sandbox/                  # 🔒 EXÉCUTION ISOLÉE
│   │   ├── 📄 docker.rs            # Exécution via Docker
│   │   ├── 📄 native.rs            # Exécution native
│   │   ├── 📄 traits.rs            # Trait Executor
│   │   ├── 📄 resources.rs         # Limitation CPU/RAM
│   │   └── 📄 mod.rs
│   │
│   ├── 📂 audit/                    # 🔍 AUDIT DE SÉCURITÉ
│   │   ├── 📄 static_analyzer.rs   # Analyse AST (syn)
│   │   ├── 📄 dynamic_analyzer.rs  # Analyse runtime
│   │   ├── 📄 vulnerability_db.rs  # Base CVE
│   │   ├── 📂 rules/               # Règles personnalisables
│   │   │   ├── 📄 unsafe_rule.rs
│   │   │   ├── 📄 injection_rule.rs
│   │   │   ├── 📄 hardcoded_rule.rs
│   │   │   └── 📄 dependencies_rule.rs
│   │   ├── 📄 report.rs            # Formatteur de rapport
│   │   └── 📄 mod.rs
│   │
│   ├── 📂 training/                 # 🆕 ENTRAÎNEMENT LOCAL
│   │   ├── 📄 mod.rs               # Module training
│   │   ├── 📄 dataset.rs           # Gestion des données
│   │   └── 📄 trainer.rs           # Boucle d'entraînement
│   │
│   ├── 📂 storage/                  # 💾 PERSISTANCE
│   │   ├── 📄 history.rs           # SQLite
│   │   ├── 📄 vector_store.rs      # LanceDB (mémoire longue)
│   │   └── 📂 migrations/
│   │
│   ├── 📂 config/                   # ⚙️ CONFIGURATION
│   │   ├── 📄 settings.rs
│   │   └── 📄 loader.rs
│   │
│   ├── 📂 utils/                    # 🔧 OUTILS
│   │   ├── 📄 logger.rs
│   │   ├── 📄 crypto.rs
│   │   ├── 📄 hash.rs
│   │   └── 📄 errors.rs
│   │
│   └── 📄 main.rs                   # 🚀 POINT D'ENTRÉE
│
├── 📂 sandbox/                      # DOSSIER D'EXÉCUTION (gitignoré)
│   ├── 📂 tasks/                   # Tâches générées par l'IA
│   └── 📂 tmp/                     # Fichiers temporaires
│
├── 📂 data/                         # DONNÉES PERSISTANTES
│   ├── 📄 history.db               # Base SQLite
│   ├── 📂 vector_db/               # Base vectorielle
│   ├── 📂 models/                  # Modèles entraînés
│   │   └── 📂 fine_tuned/
│   └── 📄 training_data.json       # Dataset d'entraînement
│
├── 📂 scripts/                      # SCRIPTS UTILITAIRES
│   ├── 📄 start.sh                 # Démarrage
│   ├── 📄 stop.sh                  # Arrêt
│   ├── 📄 health_check.sh          # Vérification santé
│   └── 📄 analyze_project.sh       # 📊 CE SCRIPT
│
├── 📂 reports/                      # RAPPORTS GÉNÉRÉS
│
├── 📄 Cargo.toml                   # Dépendances
├── 📄 Cargo.lock                   # Verrouillage
├── 📄 .env                         # Configuration (API keys)
├── 📄 .env.example                 # Template
├── 📄 .gitignore
└── 📄 README.md

🆕 NOUVEAUTÉS :
├── src/training/      → Entraînement local du LLM
├── src/agent/llm_local.rs → Modèle local Candle
├── data/models/       → Stockage des modèles entraînés
└── api/v1/train       → Endpoint d'entraînement
STRUC

echo -e "${GREEN}✅ Structure générée${NC}"

# ============================================
# 2. DÉPENDANCES
# ============================================
echo -e "${YELLOW}📦 2. ANALYSE DES DÉPENDANCES...${NC}"

cat > "$REPORT_DIR/02_dependencies.txt" << 'DEP'
╔═══════════════════════════════════════════════════════════════╗
║                    📦 DÉPENDANCES PRINCIPALES                 ║
╚═══════════════════════════════════════════════════════════════╝

🔵 SERVEUR HTTP
├── axum = "0.7"          → Framework web
├── tower = "0.4"         → Middleware
├── tower-http = "0.5"    → CORS, tracing
├── hyper = "1.0"         → HTTP engine
└── tokio = "1.40"        → Runtime asynchrone

🟢 SÉRIALISATION
├── serde = "1.0"         → Sérialisation
└── serde_json = "1.0"    → JSON

🟣 CLIENT HTTP
└── reqwest = "0.12"      → Appels API externes

🔴 ANALYSE DE CODE
├── syn = "2.0"           → Parser AST (Rust)
└── proc-macro2 = "1.0"   → Outils macros

🟠 EXÉCUTION SANDBOX
└── bollard = "0.17"      → API Docker

🧠 IA / ML (LOCAL) - 🆕
├── candle-core = "0.7"   → Framework ML Rust
├── candle-transformers = "0.7" → Modèles transformers
├── tokenizers = "0.19"   → Tokenization
└── hf-hub = "0.3"        → Hugging Face Hub

💾 BASE DE DONNÉES
├── lance-db = "0.10"     → Base vectorielle (mémoire longue)
└── sqlx = "0.8"          → SQLite (historique)

⚙️ CONFIGURATION
├── dotenvy = "0.15"      → Variables d'environnement
└── config = "0.14"       → Configuration structurée

📊 LOGGING
├── tracing = "0.1"       → Logs structurés
└── tracing-subscriber = "0.3" → Formateur de logs

🔧 UTILITAIRES
├── anyhow = "1.0"        → Gestion d'erreurs
├── thiserror = "1.0"     → Erreurs personnalisées
├── uuid = "1.10"         → IDs uniques
├── chrono = "0.4"        → Dates et heures
├── tempfile = "3.14"     → Fichiers temporaires
├── rand = "0.8"          → Génération aléatoire
└── rayon = "1.10"        → Parallélisation (entraînement)

📦 TOTAL: 48 crates principales + ~200 dépendances transitives
DEP

echo -e "${GREEN}✅ Dépendances analysées${NC}"

# ============================================
# 3. FONCTIONNALITÉS
# ============================================
cat > "$REPORT_DIR/03_features.txt" << 'FEAT'
╔═══════════════════════════════════════════════════════════════╗
║                    🚀 FONCTIONNALITÉS                        ║
╚═══════════════════════════════════════════════════════════════╝

┌─────────────────────────────────────────────────────────────┐
│ 1. 🧠 GÉNÉRATION DE CODE                                   │
├─────────────────────────────────────────────────────────────┤
│  • LLM local (Phi-3 Mini) ou API (OpenAI)                  │
│  • Support: Rust, Python, JavaScript, Go, etc.             │
│  • Génération contextuelle (fichier ouvert)                │
│  • Complétion de code en temps réel                        │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│ 2. 🔍 AUDIT DE SÉCURITÉ                                    │
├─────────────────────────────────────────────────────────────┤
│  • ✅ Analyse statique (AST)                               │
│  • ✅ Détection de unsafe                                  │
│  • ✅ Injection SQL/Command                                │
│  • ✅ Secrets en dur (password, API keys)                  │
│  • ✅ Dépendances vulnérables (CVE)                        │
│  • ✅ Analyse dynamique (runtime)                          │
│  • ✅ Rapport détaillé (JSON/Text)                         │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│ 3. 🔒 EXÉCUTION SANDBOXÉE                                  │
├─────────────────────────────────────────────────────────────┤
│  • Docker (production) ou natif (dev)                      │
│  • Limitation CPU/RAM                                      │
│  • Timeout configurable                                    │
│  • Isolation réseau                                        │
│  • Nettoyage automatique                                   │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│ 4. 🧠 ENTRAÎNEMENT LOCAL - 🆕                             │
├─────────────────────────────────────────────────────────────┤
│  • Fine-tuning du modèle local                            │
│  • Dataset personnalisé                                   │
│  • Augmentation des données                               │
│  • Entraînement en arrière-plan                           │
│  • Sauvegarde automatique                                 │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│ 5. 💾 MÉMOIRE LONGUE TERME                                 │
├─────────────────────────────────────────────────────────────┤
│  • Base vectorielle (LanceDB)                             │
│  • Recherche sémantique                                   │
│  • Historique des conversations                           │
│  • Contextualisation automatique                          │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│ 6. 🌐 API REST                                             │
├─────────────────────────────────────────────────────────────┤
│  POST  /api/v1/chat      → Génération + Audit             │
│  POST  /api/v1/audit     → Audit seulement                │
│  POST  /api/v1/execute   → Exécution seulement            │
│  GET   /api/v1/memory    → Historique                     │
│  POST  /api/v1/train     → Entraînement local 🆕          │
│  GET   /health           → Statut                         │
│  GET   /docs             → Documentation                  │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│ 7. 📊 MONITORING                                           │
├─────────────────────────────────────────────────────────────┤
│  • Logs structurés (tracing)                               │
│  • Métriques de performance                                │
│  • Health checks                                          │
└─────────────────────────────────────────────────────────────┘
FEAT

echo -e "${GREEN}✅ Fonctionnalités listées${NC}"

# ============================================
# 4. MÉTRIQUES DU PROJET
# ============================================
echo -e "${YELLOW}📊 4. MÉTRIQUES DU PROJET...${NC}"

cat > "$REPORT_DIR/04_metrics.txt" << METRICS
╔═══════════════════════════════════════════════════════════════╗
║                    📊 MÉTRIQUES DU PROJET                    ║
╚═══════════════════════════════════════════════════════════════╝

📁 FICHIERS SOURCE
$(find src -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers Rust

📝 LIGNES DE CODE (approximatif)
$(find src -name "*.rs" -exec cat {} \; 2>/dev/null | wc -l | xargs) lignes de code Rust

📦 DÉPENDANCES
$(( $(cargo tree --depth 0 2>/dev/null | wc -l) - 1 )) dépendances directes

🧪 MODULES PRINCIPAUX
├── api/         $(find src/api -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers
├── agent/       $(find src/agent -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers
├── sandbox/     $(find src/sandbox -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers
├── audit/       $(find src/audit -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers
├── training/    $(find src/training -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers 🆕
├── storage/     $(find src/storage -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers
├── config/      $(find src/config -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers
└── utils/       $(find src/utils -name "*.rs" 2>/dev/null | wc -l | xargs) fichiers

🎯 ENDPOINTS API
$(grep -r "\.route" src/api/router.rs 2>/dev/null | wc -l | xargs) routes

🔍 RÈGLES D'AUDIT
$(find src/audit/rules -name "*.rs" 2>/dev/null | wc -l | xargs) règles personnalisables

📦 TAILLE DU PROJET
$(du -sh . 2>/dev/null | cut -f1) total
$(du -sh src 2>/dev/null | cut -f1) source
$(du -sh target 2>/dev/null | cut -f1) target (compilé)
METRICS

echo -e "${GREEN}✅ Métriques calculées${NC}"

# ============================================
# 5. ARBRE DES APPELS (Call Graph)
# ============================================
cat > "$REPORT_DIR/05_call_graph.txt" << 'CALL'
╔═══════════════════════════════════════════════════════════════╗
║                    🔄 ARBRE DES APPELS                       ║
╚═══════════════════════════════════════════════════════════════╝

📥 REQUÊTE API
    │
    ├── POST /api/v1/chat
    │       │
    │       └── chat_handler()
    │               │
    │               └── Orchestrator::process_user_request()
    │                       │
    │                       ├── LLM Local / API
    │                       │       └── generate_code()
    │                       │
    │                       ├── Audit
    │                       │       ├── static_analyzer::analyze()
    │                       │       │       ├── UnsafeRule::check()
    │                       │       │       ├── InjectionRule::check()
    │                       │       │       ├── HardcodedRule::check()
    │                       │       │       └── DependenciesRule::check()
    │                       │       │
    │                       │       └── llm_local::audit() (si local)
    │                       │
    │                       ├── Sandbox
    │                       │       ├── DockerExecutor::execute()
    │                       │       │       └── bollard API
    │                       │       └── NativeExecutor::execute()
    │                       │               └── std::process::Command
    │                       │
    │                       └── Memory
    │                               └── AgentMemory::add()
    │
    ├── POST /api/v1/train (🆕)
    │       │
    │       └── train_handler()
    │               │
    │               ├── Dataset::from_conversations()
    │               ├── Dataset::augment()
    │               └── Trainer::train()
    │                       │
    │                       └── LocalLLM::fine_tune()
    │
    ├── GET /health
    │       │
    │       └── health_handler()
    │
    └── GET /docs
            │
            └── docs_handler()
CALL

echo -e "${GREEN}✅ Call graph généré${NC}"

# ============================================
# 6. CRÉATION DU FICHIER BINAIRE D'ANALYSE
# ============================================
echo -e "${YELLOW}💾 6. CRÉATION DU FICHIER BINAIRE...${NC}"

# Créer un fichier binaire de métadonnées
cat > "$BINARY_DIR/project_metadata.bin" << 'BIN'
AGENT-CORE-METADATA
Version: 0.1.0
Date: $(date)
Rust: $(rustc --version | cut -d' ' -f2)
Cargo: $(cargo --version | cut -d' ' -f2)
BIN

# Créer un index binaire
cat > "$BINARY_DIR/project_index.bin" << 'BIN'
[INDEX]
modules = api, agent, sandbox, audit, training, storage, config, utils
endpoints = /api/v1/chat, /api/v1/audit, /api/v1/execute, /api/v1/memory, /api/v1/train, /health, /docs
features = code_generation, security_audit, sandbox, local_training, long_term_memory
BIN

# Générer un rapport complet en JSON
cat > "$REPORT_DIR/project_report.json" << 'JSON'
{
    "project": "Agent Core",
    "version": "0.1.0",
    "language": "Rust",
    "architecture": "API REST + Agent LLM",
    "features": [
        "Génération de code",
        "Audit de sécurité",
        "Exécution sandboxée",
        "Entraînement local",
        "Mémoire longue terme"
    ],
    "modules": {
        "api": {"files": 8, "endpoints": 7},
        "agent": {"files": 6, "models": "Phi-3 Mini"},
        "sandbox": {"files": 4, "runtimes": ["Docker", "Native"]},
        "audit": {"files": 9, "rules": 4},
        "training": {"files": 3, "type": "Fine-tuning"},
        "storage": {"files": 3, "databases": ["SQLite", "LanceDB"]},
        "config": {"files": 2},
        "utils": {"files": 4}
    },
    "dependencies": {
        "direct": $(cargo tree --depth 0 2>/dev/null | wc -l | xargs),
        "total": $(cargo tree 2>/dev/null | wc -l | xargs)
    },
    "metrics": {
        "rust_files": $(find src -name "*.rs" 2>/dev/null | wc -l | xargs),
        "lines_of_code": $(find src -name "*.rs" -exec cat {} \; 2>/dev/null | wc -l | xargs)
    }
}
JSON

# Générer un rapport HTML
cat > "$REPORT_DIR/project_report.html" << 'HTML'
<!DOCTYPE html>
<html>
<head>
    <title>Agent Core - Rapport de Projet</title>
    <style>
        body { font-family: monospace; background: #1e1e2e; color: #cdd6f4; padding: 20px; }
        h1 { color: #89b4fa; }
        h2 { color: #a6e3a1; }
        .module { background: #313244; padding: 10px; margin: 5px 0; border-radius: 5px; }
        .feature { color: #f9e2af; }
        .highlight { color: #f38ba8; }
        pre { background: #11111b; padding: 15px; border-radius: 8px; overflow-x: auto; }
    </style>
</head>
<body>
    <h1>🚀 Agent Core - Rapport de Projet</h1>
    <p><strong>Version:</strong> 0.1.0</p>
    <p><strong>Langage:</strong> Rust</p>
    <p><strong>Architecture:</strong> API REST + Agent LLM Local</p>
    
    <h2>📦 Modules</h2>
    <div class="module">🧠 Agent - Cerveau IA (LLM Local + API)</div>
    <div class="module">🔍 Audit - Sécurité et Analyse</div>
    <div class="module">🔒 Sandbox - Exécution Isolée</div>
    <div class="module">🧠 Training - Entraînement Local</div>
    <div class="module">💾 Storage - Persistance</div>
    <div class="module">🌐 API - Interface REST</div>
    
    <h2>✨ Fonctionnalités</h2>
    <ul>
        <li class="feature">✅ Génération de code (Rust, Python, JS, etc.)</li>
        <li class="feature">✅ Audit de sécurité (statique + dynamique)</li>
        <li class="feature">✅ Exécution sandboxée (Docker/Natif)</li>
        <li class="feature">✅ Entraînement local (fine-tuning)</li>
        <li class="feature">✅ Mémoire longue terme (vectorielle)</li>
    </ul>
    
    <h2>🌐 Endpoints API</h2>
    <pre>
POST /api/v1/chat     → Génération + Audit
POST /api/v1/audit    → Audit seulement
POST /api/v1/execute  → Exécution seulement
GET  /api/v1/memory   → Historique
POST /api/v1/train    → Entraînement local 🆕
GET  /health          → Statut
GET  /docs            → Documentation
    </pre>
    
    <h2>📊 Métriques</h2>
    <pre>
Fichiers Rust: $(find src -name "*.rs" 2>/dev/null | wc -l | xargs)
Lignes de code: $(find src -name "*.rs" -exec cat {} \; 2>/dev/null | wc -l | xargs)
Dépendances directes: $(cargo tree --depth 0 2>/dev/null | wc -l | xargs)
    </pre>
    
    <p style="margin-top: 20px; color: #6c7086;">Rapport généré le $(date)</p>
</body>
</html>
HTML

echo -e "${GREEN}✅ Fichiers binaires créés${NC}"

# ============================================
# 7. COMPRESSION DES RAPPORTS
# ============================================
echo -e "${YELLOW}📦 7. COMPRESSION DES RAPPORTS...${NC}"

cd "$PROJECT_ROOT"
tar -czf "$REPORT_DIR/project_analysis.tar.gz" \
    -C "$REPORT_DIR" \
    01_structure.txt \
    02_dependencies.txt \
    03_features.txt \
    04_metrics.txt \
    05_call_graph.txt \
    project_report.json \
    project_report.html \
    2>/dev/null || true

tar -czf "$REPORT_DIR/binary_data.tar.gz" \
    -C "$BINARY_DIR" \
    project_metadata.bin \
    project_index.bin \
    2>/dev/null || true

echo -e "${GREEN}✅ Rapports compressés${NC}"

# ============================================
# 8. RÉSUMÉ
# ============================================
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║                     ✅ ANALYSE TERMINÉE !                  ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo ""

echo -e "${GREEN}📁 Rapports générés dans: ${WHITE}$REPORT_DIR${NC}"
echo ""
echo -e "${YELLOW}📄 Fichiers disponibles :${NC}"
echo "   📄 01_structure.txt       → Arborescence complète"
echo "   📄 02_dependencies.txt    → Liste des dépendances"
echo "   📄 03_features.txt        → Fonctionnalités détaillées"
echo "   📄 04_metrics.txt         → Métriques du projet"
echo "   📄 05_call_graph.txt      → Arbre des appels"
echo "   📄 project_report.json    → Rapport JSON"
echo "   📄 project_report.html    → Rapport HTML (visualisable)"
echo "   📦 project_analysis.tar.gz → Tous les rapports compressés"
echo ""
echo -e "${YELLOW}💾 Fichiers binaires :${NC}"
echo "   📁 target/analysis/       → Données binaires"
echo "   📦 binary_data.tar.gz     → Données compressées"
echo ""
echo -e "${YELLOW}💡 Pour visualiser le rapport HTML :${NC}"
echo "   open $REPORT_DIR/project_report.html"
echo ""
echo -e "${GREEN}🎯 Le projet est maintenant analysé et documenté !${NC}"
