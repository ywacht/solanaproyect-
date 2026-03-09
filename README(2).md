# 🎓 Academic Credentials — Solana Blockchain

Sistema de credenciales académicas digitales verificables en la blockchain de Solana, construido con **Rust + Anchor Framework**.

---

## 📐 Arquitectura del Contrato

```
academic_credentials/
├── programs/
│   └── academic_credentials/
│       └── src/
│           └── lib.rs          ← Smart contract principal (Rust)
├── tests/
│   └── academic_credentials.ts ← Tests de integración (TypeScript)
├── Anchor.toml                  ← Configuración del proyecto
└── README.md
```

---

## 🗂️ Tipos de Credenciales

| Tipo | Descripción | Datos clave |
|------|-------------|-------------|
| **Diploma** | Título universitario | Grado, especialidad, GPA, PDF en IPFS |
| **CourseCertificate** | Certificado de curso | Nombre, código, horas, calificación |
| **SkillBadge** | Insignia de habilidad | Nombre, nivel (Beginner→Expert), imagen |
| **AcademicTranscript** | Historial académico completo | Créditos, GPA global, hash de integridad |

---

## ⚡ Instrucciones del Contrato

### 1. `initialize_institution`
Registra una institución educativa. Solo puede llamarse una vez por wallet admin.

```typescript
await program.methods
  .initializeInstitution("Mi Universidad", "México", "https://uni.edu")
  .accounts({ institution: institutionPda, admin, systemProgram })
  .rpc();
```

### 2. `issue_diploma`
Emite un diploma universitario on-chain.

```typescript
await program.methods
  .issueDiploma(
    "CRED-2024-001",        // ID único de la credencial
    "Juan Pérez",           // Nombre del estudiante
    "A2021-0042",           // Matrícula
    "Ing. en Sistemas",     // Grado
    "Redes y Seguridad",    // Especialidad
    new anchor.BN(timestamp), // Fecha de graduación
    3.9,                    // GPA (opcional)
    "QmIPFSHash..."         // Hash IPFS del documento (opcional)
  ).accounts({...}).rpc();
```

### 3. `issue_course_certificate`
Emite un certificado de curso completado.

### 4. `issue_skill_badge`
Emite una insignia de habilidad con nivel (Beginner, Intermediate, Advanced, Expert).

### 5. `issue_academic_transcript`
Emite el historial académico completo con hash de integridad SHA-256.

### 6. `revoke_credential`
Revoca una credencial. Solo el admin emisor puede hacerlo.

### 7. `verify_credential`
Instrucción de lectura que reporta el estado actual de la credencial en los logs.

### 8. `update_institution`
Actualiza nombre, sitio web o estado activo/inactivo de la institución.

---

## 🔐 Seguridad

- **PDAs deterministicos**: Cada credencial tiene dirección única derivada de `[b"credential", institution_pubkey, credential_id]`
- **Control de acceso**: Solo el wallet `admin` registrado en la institución puede emitir y revocar
- **Inmutabilidad**: Las credenciales emitidas no pueden modificarse, solo revocarse
- **Integridad de documentos**: El historial académico incluye hash SHA-256 del PDF original
- **Overflow protection**: Todos los contadores usan `checked_add`

---

## 🏗️ PDAs (Program Derived Addresses)

```
Institution PDA = ["institution", admin_pubkey]
Credential PDA  = ["credential", institution_pubkey, credential_id_bytes]
```

---

## 🛠️ Setup e instalación

### Prerrequisitos
```bash
# Instalar Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Instalar Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Instalar Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest && avm use latest
```

### Compilar y deployar
```bash
# Clonar / entrar al proyecto
cd academic_credentials

# Instalar dependencias JS
yarn install

# Compilar el smart contract
anchor build

# Ejecutar tests en localnet
anchor test

# Deploy en devnet
anchor deploy --provider.cluster devnet
```

---

## 🧪 Tests incluidos

| # | Test | Verifica |
|---|------|----------|
| 1 | Inicializar institución | Registro correcto de la institución |
| 2 | Emitir diploma | Credencial de tipo Diploma on-chain |
| 3 | Verificar credencial | Estado válido en logs |
| 4 | Emitir certificado de curso | Credencial CourseCertificate |
| 5 | Emitir insignia de habilidad | Credencial SkillBadge con nivel |
| 6 | Revocar credencial | Revocación con razón |
| 7 | Error: doble revocación | Protección AlreadyRevoked |
| 8 | Error: no-admin | Protección Unauthorized |

---

## 🗺️ Roadmap sugerido

- [ ] **Frontend React/Next.js** — App para que estudiantes vean sus credenciales
- [ ] **NFT Metadata** — Emitir cada credencial también como NFT (Metaplex)
- [ ] **QR de verificación** — Link público para que empleadores verifiquen
- [ ] **Multi-institución** — Soporte para que múltiples admins emitan bajo la misma institución
- [ ] **Mainnet deploy** — Migración a Solana Mainnet Beta
- [ ] **Integración IPFS** — Upload automático de documentos PDF al emitir

---

## 📜 Licencia

MIT — Libre para uso académico y comercial.
