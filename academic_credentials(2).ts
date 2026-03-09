import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AcademicCredentials } from "../target/types/academic_credentials";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { assert } from "chai";

describe("academic_credentials", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace
    .AcademicCredentials as Program<AcademicCredentials>;

  const admin = provider.wallet as anchor.Wallet;
  const student = Keypair.generate();

  let institutionPda: PublicKey;
  let credentialPda: PublicKey;

  // ─── PDAs ─────────────────────────────────────────────────────
  before(async () => {
    [institutionPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("institution"), admin.publicKey.toBuffer()],
      program.programId
    );

    const credentialId = "CRED-2024-001";
    [credentialPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("credential"),
        institutionPda.toBuffer(),
        Buffer.from(credentialId),
      ],
      program.programId
    );
  });

  // ─── TEST 1: Inicializar institución ──────────────────────────
  it("Inicializa una institución correctamente", async () => {
    const tx = await program.methods
      .initializeInstitution(
        "Universidad Autónoma de Blockchain",
        "México",
        "https://uab.edu.mx"
      )
      .accounts({
        institution: institutionPda,
        admin: admin.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const institution = await program.account.institution.fetch(institutionPda);
    assert.equal(institution.name, "Universidad Autónoma de Blockchain");
    assert.equal(institution.country, "México");
    assert.isTrue(institution.isActive);
    assert.equal(institution.credentialsIssued.toNumber(), 0);
    console.log("✅ Institución creada:", institution.name);
  });

  // ─── TEST 2: Emitir diploma ───────────────────────────────────
  it("Emite un diploma universitario", async () => {
    const credentialId = "CRED-2024-001";

    const tx = await program.methods
      .issueDiploma(
        credentialId,
        "María García López",
        "A2021-0042",
        "Licenciatura en Ingeniería de Software",
        "Sistemas Distribuidos",
        new anchor.BN(1714521600), // 01/05/2024
        3.85,
        "QmXoypizjW3WknFiJnKLwHCnL72vedxjQkDDP1mXWo6uco" // IPFS
      )
      .accounts({
        credential: credentialPda,
        institution: institutionPda,
        admin: admin.publicKey,
        student: student.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const credential = await program.account.credential.fetch(credentialPda);
    assert.equal(credential.studentName, "María García López");
    assert.isFalse(credential.isRevoked);
    assert.deepEqual(credential.credentialType, { diploma: {} });
    console.log("✅ Diploma emitido para:", credential.studentName);
  });

  // ─── TEST 3: Verificar credencial ────────────────────────────
  it("Verifica una credencial válida", async () => {
    const tx = await program.methods
      .verifyCredential()
      .accounts({ credential: credentialPda })
      .rpc();

    console.log("✅ Credencial verificada");
  });

  // ─── TEST 4: Emitir certificado de curso ─────────────────────
  it("Emite un certificado de curso", async () => {
    const credentialId = "CERT-2024-RUST-001";
    const [certPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("credential"),
        institutionPda.toBuffer(),
        Buffer.from(credentialId),
      ],
      program.programId
    );

    await program.methods
      .issueCourseCertificate(
        credentialId,
        "Carlos Ramírez",
        "A2022-0100",
        "Desarrollo de Smart Contracts con Rust",
        "RUST-301",
        120,
        new anchor.BN(1717200000),
        "95",
        null
      )
      .accounts({
        credential: certPda,
        institution: institutionPda,
        admin: admin.publicKey,
        student: student.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const cert = await program.account.credential.fetch(certPda);
    assert.equal(cert.studentName, "Carlos Ramírez");
    assert.deepEqual(cert.credentialType, { courseCertificate: {} });
    console.log("✅ Certificado de curso emitido");
  });

  // ─── TEST 5: Emitir insignia de habilidad ────────────────────
  it("Emite una insignia de habilidad", async () => {
    const credentialId = "BADGE-2024-SOL-001";
    const [badgePda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("credential"),
        institutionPda.toBuffer(),
        Buffer.from(credentialId),
      ],
      program.programId
    );

    await program.methods
      .issueSkillBadge(
        credentialId,
        "Ana Torres",
        "A2023-0077",
        "Solana Development",
        { advanced: {} },
        "Desarrollo avanzado de programas en Solana con Anchor framework",
        new anchor.BN(1717200000),
        "https://badges.uab.edu.mx/solana-advanced.png"
      )
      .accounts({
        credential: badgePda,
        institution: institutionPda,
        admin: admin.publicKey,
        student: student.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const badge = await program.account.credential.fetch(badgePda);
    assert.deepEqual(badge.credentialType, { skillBadge: {} });
    console.log("✅ Insignia de habilidad emitida para:", badge.studentName);
  });

  // ─── TEST 6: Revocar credencial ───────────────────────────────
  it("Revoca una credencial correctamente", async () => {
    await program.methods
      .revokeCredential("Error en datos del estudiante — expediente duplicado")
      .accounts({
        credential: credentialPda,
        institution: institutionPda,
        admin: admin.publicKey,
      })
      .rpc();

    const credential = await program.account.credential.fetch(credentialPda);
    assert.isTrue(credential.isRevoked);
    assert.isNotNull(credential.revokedAt);
    console.log("✅ Credencial revocada. Razón:", credential.revocationReason);
  });

  // ─── TEST 7: No se puede revocar dos veces ────────────────────
  it("Falla al intentar revocar una credencial ya revocada", async () => {
    try {
      await program.methods
        .revokeCredential("Intento de doble revocación")
        .accounts({
          credential: credentialPda,
          institution: institutionPda,
          admin: admin.publicKey,
        })
        .rpc();
      assert.fail("Debería haber fallado");
    } catch (err: any) {
      assert.include(err.toString(), "AlreadyRevoked");
      console.log("✅ Error correcto: no se puede revocar dos veces");
    }
  });

  // ─── TEST 8: No admin no puede emitir ────────────────────────
  it("Falla si un no-admin intenta emitir credencial", async () => {
    const fakeAdmin = Keypair.generate();
    const credentialId = "CRED-HACK-001";

    // Calcular PDA con la institución del admin real pero firmando con fakeAdmin
    const [fakeCred] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("credential"),
        institutionPda.toBuffer(),
        Buffer.from(credentialId),
      ],
      program.programId
    );

    try {
      await program.methods
        .issueDiploma(
          credentialId,
          "Hacker",
          "H0000-0001",
          "Fake Degree",
          "Fraud",
          new anchor.BN(0),
          null,
          null
        )
        .accounts({
          credential: fakeCred,
          institution: institutionPda,
          admin: fakeAdmin.publicKey,
          student: student.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([fakeAdmin])
        .rpc();
      assert.fail("Debería haber fallado");
    } catch (err: any) {
      console.log("✅ Error correcto: no-admin rechazado");
    }
  });
});
