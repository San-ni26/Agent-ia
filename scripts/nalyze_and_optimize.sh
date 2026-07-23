cat > scripts/analyze_and_optimize.sh << 'EOF'
#!/bin/bash

# ============================================
# AGENT CORE - Analyse & Optimisation
# Script complet de diagnostic et correction
# ============================================

set -e

# Couleurs
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
MAGENTA='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m'

echo -e "${BLUE}╔══════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║     🔍 AGENT CORE - Analyse & Optimisation              ║${NC}"
echo -e "${BLUE}╚══════════════════════════════════════════════════════════╝${NC}"
echo ""

# ============================================
# 1. Analyse de la structure du projet
# ============================================
echo -e "${YELLOW}📊 1. ANALYSE DE LA STRUCTURE${NC}"
echo ""

echo -e "${CYAN}📁 Structure des dossiers:${NC}"
tree -L 3 -I "target|data|sandbox" 2>/dev/null || find . -type d -not -path "*/target/*" -not -path "*/data/*" -not -path "*/sandbox/*" -not -path "*/.git/*" | head -30

echo ""
echo -e "${CYAN}📄 Fichiers sources:${NC}"
echo -e "   $(find src -name "*.rs" 2>/dev/null | wc -l) fichiers Rust"
echo -e "   $(find src -name "*.txt" 2>/dev/null | wc -l) fichiers de prompts"
echo -e "   $(find . -name "*.toml" 2>/dev/null | wc -l) fichiers TOML"
echo ""

# ============================================
# 2. Analyse des dépendances
# ============================================
echo -e "${YELLOW}📦 2. ANALYSE DES DÉPENDANCES${NC}"
echo ""

echo -e "${CYAN}📋 Dépendances principales:${NC}"
grep -E '^[a-z]' Cargo.toml | grep -v '^\[.*\]' | grep -v '^#' | head -20

echo ""
echo -e "${CYAN}🔍 Vérification des vulnérabilités:${NC}"
if command -v cargo-audit &> /dev/null; then
    cargo audit 2>&1 | head -10
else
    echo -e "${YELLOW}⚠️ cargo-audit non installé. Installation...${NC}"
    cargo install cargo-audit
fi

# ============================================
# 3. Analyse du code (clippy)
# ============================================
echo ""
echo -e "${YELLOW}🔬 3. ANALYSE STATIQUE DU CODE (Clippy)${NC}"
echo ""

echo -e "${CYAN}🧹 Exécution de Clippy:${NC}"
cargo clippy -- -D warnings 2>&1 | tee /tmp/clippy_output.txt

if [ $? -eq 0 ]; then
    echo -e "${GREEN}✅ Aucun warning Clippy détecté !${NC}"
else
    echo -e "${YELLOW}⚠️ Des warnings ont été détectés. Correction automatique...${NC}"
    cargo clippy --fix --allow-dirty 2>&1
fi

# ============================================
# 4. Analyse de la couverture de code
# ============================================
echo ""
echo -e "${YELLOW}📊 4. ANALYSE DE LA COUVERTURE${NC}"
echo ""

echo -e "${CYAN}🧪 Tests unitaires:${NC}"
cargo test --no-run 2>&1 | head -5

echo -e "${CYAN}📈 Couverture (si disponible):${NC}"
if command -v cargo-tarpaulin &> /dev/null; then
    cargo tarpaulin --out Html --output-dir target/coverage 2>&1 | tail -10
else
    echo -e "${YELLOW}⚠️ cargo-tarpaulin non installé. Installation...${NC}"
    cargo install cargo-tarpaulin
fi

# ============================================
# 5. Génération de la documentation
# ============================================
echo ""
echo -e "${YELLOW}📚 5. GÉNÉRATION DE LA DOCUMENTATION${NC}"
echo ""

echo -e "${CYAN}📖 Génération de la doc Rust:${NC}"
cargo doc --no-deps --open 2>&1 | tail -5

echo -e "${CYAN}📝 Génération du README:${NC}"
cat > README.md << 'README_EOF'
# 🚀 Agent Core - IA Programmatrice & Auditrice

## 📋 Description
Agent IA complet avec capacités de génération de code, audit de sécurité, exécution sandboxée et entraînement local.

## 🎯 Fonctionnalités
- ✅ **Génération de code** (Rust, Python, JavaScript)
- ✅ **Audit de sécurité** (Statique + Dynamique)
- ✅ **Exécution sandboxée** (Docker/Natif)
- ✅ **Entraînement local** (Fine-tuning)
- ✅ **API REST complète**
- ✅ **Mémoire conversationnelle**
- ✅ **Multi-langages**

## 🏗️ Architecture