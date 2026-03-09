use anchor_lang::prelude::*;

declare_id!("AcadCred11111111111111111111111111111111111");

// ============================================================
//  ACADEMIC CREDENTIALS — Solana Smart Contract
//  Permite a instituciones emitir credenciales digitales
//  verificables en la blockchain de Solana.
// ============================================================

#[program]
pub mod academic_credentials {
    use super::*;

    // ----------------------------------------------------------
    // 1. INICIALIZAR INSTITUCIÓN
    //    Solo una vez por institución. Registra la wallet admin.
    // ----------------------------------------------------------
    pub fn initialize_institution(
        ctx: Context<InitializeInstitution>,
        name: String,
        country: String,
        website: String,
    ) -> Result<()> {
        require!(name.len() <= 100, CredentialError::NameTooLong);
        require!(country.len() <= 60, CredentialError::FieldTooLong);
        require!(website.len() <= 100, CredentialError::FieldTooLong);

        let institution = &mut ctx.accounts.institution;
        institution.admin = ctx.accounts.admin.key();
        institution.name = name;
        institution.country = country;
        institution.website = website;
        institution.credentials_issued = 0;
        institution.is_active = true;
        institution.created_at = Clock::get()?.unix_timestamp;

        emit!(InstitutionCreated {
            institution: institution.key(),
            admin: institution.admin,
            name: institution.name.clone(),
        });

        msg!("Institución registrada: {}", institution.name);
        Ok(())
    }

    // ----------------------------------------------------------
    // 2. EMITIR DIPLOMA / TÍTULO
    // ----------------------------------------------------------
    pub fn issue_diploma(
        ctx: Context<IssueCredential>,
        credential_id: String,
        student_name: String,
        student_id: String,
        degree: String,
        major: String,
        graduation_date: i64,
        gpa: Option<f32>,
        ipfs_hash: Option<String>,
    ) -> Result<()> {
        require_institution_active(&ctx.accounts.institution)?;
        validate_credential_fields(&credential_id, &student_name, &student_id)?;
        require!(degree.len() <= 100, CredentialError::FieldTooLong);

        let credential = &mut ctx.accounts.credential;
        let institution = &mut ctx.accounts.institution;

        credential.credential_type = CredentialType::Diploma;
        credential.credential_id = credential_id.clone();
        credential.institution = institution.key();
        credential.student_name = student_name.clone();
        credential.student_wallet = ctx.accounts.student.key();
        credential.student_id = student_id;
        credential.issued_at = Clock::get()?.unix_timestamp;
        credential.is_revoked = false;
        credential.issuer = ctx.accounts.admin.key();

        credential.metadata = CredentialMetadata::Diploma(DiplomaData {
            degree,
            major,
            graduation_date,
            gpa,
            ipfs_hash: ipfs_hash.unwrap_or_default(),
        });

        institution.credentials_issued = institution
            .credentials_issued
            .checked_add(1)
            .ok_or(CredentialError::Overflow)?;

        emit!(CredentialIssued {
            credential_id,
            credential_type: CredentialType::Diploma,
            institution: institution.key(),
            student: ctx.accounts.student.key(),
            student_name,
            issued_at: credential.issued_at,
        });

        msg!("Diploma emitido para: {}", credential.student_name);
        Ok(())
    }

    // ----------------------------------------------------------
    // 3. EMITIR CERTIFICADO DE CURSO
    // ----------------------------------------------------------
    pub fn issue_course_certificate(
        ctx: Context<IssueCredential>,
        credential_id: String,
        student_name: String,
        student_id: String,
        course_name: String,
        course_code: String,
        duration_hours: u32,
        completion_date: i64,
        grade: Option<String>,
        ipfs_hash: Option<String>,
    ) -> Result<()> {
        require_institution_active(&ctx.accounts.institution)?;
        validate_credential_fields(&credential_id, &student_name, &student_id)?;
        require!(course_name.len() <= 120, CredentialError::FieldTooLong);

        let credential = &mut ctx.accounts.credential;
        let institution = &mut ctx.accounts.institution;

        credential.credential_type = CredentialType::CourseCertificate;
        credential.credential_id = credential_id.clone();
        credential.institution = institution.key();
        credential.student_name = student_name.clone();
        credential.student_wallet = ctx.accounts.student.key();
        credential.student_id = student_id;
        credential.issued_at = Clock::get()?.unix_timestamp;
        credential.is_revoked = false;
        credential.issuer = ctx.accounts.admin.key();

        credential.metadata = CredentialMetadata::CourseCertificate(CourseCertData {
            course_name,
            course_code,
            duration_hours,
            completion_date,
            grade: grade.unwrap_or_default(),
            ipfs_hash: ipfs_hash.unwrap_or_default(),
        });

        institution.credentials_issued = institution
            .credentials_issued
            .checked_add(1)
            .ok_or(CredentialError::Overflow)?;

        emit!(CredentialIssued {
            credential_id,
            credential_type: CredentialType::CourseCertificate,
            institution: institution.key(),
            student: ctx.accounts.student.key(),
            student_name,
            issued_at: credential.issued_at,
        });

        msg!("Certificado de curso emitido");
        Ok(())
    }

    // ----------------------------------------------------------
    // 4. EMITIR INSIGNIA DE HABILIDAD (BADGE)
    // ----------------------------------------------------------
    pub fn issue_skill_badge(
        ctx: Context<IssueCredential>,
        credential_id: String,
        student_name: String,
        student_id: String,
        skill_name: String,
        skill_level: SkillLevel,
        description: String,
        awarded_date: i64,
        badge_image_uri: Option<String>,
    ) -> Result<()> {
        require_institution_active(&ctx.accounts.institution)?;
        validate_credential_fields(&credential_id, &student_name, &student_id)?;
        require!(skill_name.len() <= 80, CredentialError::FieldTooLong);
        require!(description.len() <= 200, CredentialError::FieldTooLong);

        let credential = &mut ctx.accounts.credential;
        let institution = &mut ctx.accounts.institution;

        credential.credential_type = CredentialType::SkillBadge;
        credential.credential_id = credential_id.clone();
        credential.institution = institution.key();
        credential.student_name = student_name.clone();
        credential.student_wallet = ctx.accounts.student.key();
        credential.student_id = student_id;
        credential.issued_at = Clock::get()?.unix_timestamp;
        credential.is_revoked = false;
        credential.issuer = ctx.accounts.admin.key();

        credential.metadata = CredentialMetadata::SkillBadge(SkillBadgeData {
            skill_name,
            skill_level,
            description,
            awarded_date,
            badge_image_uri: badge_image_uri.unwrap_or_default(),
        });

        institution.credentials_issued = institution
            .credentials_issued
            .checked_add(1)
            .ok_or(CredentialError::Overflow)?;

        emit!(CredentialIssued {
            credential_id,
            credential_type: CredentialType::SkillBadge,
            institution: institution.key(),
            student: ctx.accounts.student.key(),
            student_name,
            issued_at: credential.issued_at,
        });

        msg!("Insignia de habilidad emitida");
        Ok(())
    }

    // ----------------------------------------------------------
    // 5. EMITIR HISTORIAL ACADÉMICO COMPLETO (TRANSCRIPT)
    // ----------------------------------------------------------
    pub fn issue_academic_transcript(
        ctx: Context<IssueCredential>,
        credential_id: String,
        student_name: String,
        student_id: String,
        program: String,
        total_credits: u32,
        overall_gpa: f32,
        start_date: i64,
        end_date: i64,
        ipfs_hash: String,         // PDF del historial en IPFS
        transcript_hash: String,   // SHA-256 del documento original
    ) -> Result<()> {
        require_institution_active(&ctx.accounts.institution)?;
        validate_credential_fields(&credential_id, &student_name, &student_id)?;
        require!(program.len() <= 100, CredentialError::FieldTooLong);
        require!(ipfs_hash.len() <= 80, CredentialError::FieldTooLong);
        require!(transcript_hash.len() <= 64, CredentialError::FieldTooLong);
        require!(overall_gpa >= 0.0 && overall_gpa <= 4.0, CredentialError::InvalidGpa);

        let credential = &mut ctx.accounts.credential;
        let institution = &mut ctx.accounts.institution;

        credential.credential_type = CredentialType::AcademicTranscript;
        credential.credential_id = credential_id.clone();
        credential.institution = institution.key();
        credential.student_name = student_name.clone();
        credential.student_wallet = ctx.accounts.student.key();
        credential.student_id = student_id;
        credential.issued_at = Clock::get()?.unix_timestamp;
        credential.is_revoked = false;
        credential.issuer = ctx.accounts.admin.key();

        credential.metadata = CredentialMetadata::AcademicTranscript(TranscriptData {
            program,
            total_credits,
            overall_gpa,
            start_date,
            end_date,
            ipfs_hash,
            transcript_hash,
        });

        institution.credentials_issued = institution
            .credentials_issued
            .checked_add(1)
            .ok_or(CredentialError::Overflow)?;

        emit!(CredentialIssued {
            credential_id,
            credential_type: CredentialType::AcademicTranscript,
            institution: institution.key(),
            student: ctx.accounts.student.key(),
            student_name,
            issued_at: credential.issued_at,
        });

        msg!("Historial académico emitido");
        Ok(())
    }

    // ----------------------------------------------------------
    // 6. REVOCAR CREDENCIAL
    //    Solo el admin de la institución emisora puede revocar.
    // ----------------------------------------------------------
    pub fn revoke_credential(
        ctx: Context<RevokeCredential>,
        reason: String,
    ) -> Result<()> {
        require!(reason.len() <= 200, CredentialError::FieldTooLong);

        let credential = &mut ctx.accounts.credential;
        require!(!credential.is_revoked, CredentialError::AlreadyRevoked);

        // Verificar que quien revoca es el admin de la institución emisora
        require!(
            ctx.accounts.institution.admin == ctx.accounts.admin.key(),
            CredentialError::Unauthorized
        );
        require!(
            credential.institution == ctx.accounts.institution.key(),
            CredentialError::WrongInstitution
        );

        credential.is_revoked = true;
        credential.revocation_reason = Some(reason.clone());
        credential.revoked_at = Some(Clock::get()?.unix_timestamp);

        emit!(CredentialRevoked {
            credential: credential.key(),
            credential_id: credential.credential_id.clone(),
            reason,
            revoked_at: credential.revoked_at.unwrap(),
        });

        msg!("Credencial revocada: {}", credential.credential_id);
        Ok(())
    }

    // ----------------------------------------------------------
    // 7. ACTUALIZAR INSTITUCIÓN
    // ----------------------------------------------------------
    pub fn update_institution(
        ctx: Context<UpdateInstitution>,
        name: Option<String>,
        website: Option<String>,
        is_active: Option<bool>,
    ) -> Result<()> {
        let institution = &mut ctx.accounts.institution;

        if let Some(n) = name {
            require!(n.len() <= 100, CredentialError::NameTooLong);
            institution.name = n;
        }
        if let Some(w) = website {
            require!(w.len() <= 100, CredentialError::FieldTooLong);
            institution.website = w;
        }
        if let Some(active) = is_active {
            institution.is_active = active;
        }

        msg!("Institución actualizada");
        Ok(())
    }

    // ----------------------------------------------------------
    // 8. VERIFICAR CREDENCIAL (instrucción de solo lectura)
    //    Devuelve el estado actual en los logs.
    // ----------------------------------------------------------
    pub fn verify_credential(ctx: Context<VerifyCredential>) -> Result<()> {
        let credential = &ctx.accounts.credential;

        if credential.is_revoked {
            msg!("INVÁLIDA — Credencial revocada. Razón: {}",
                credential.revocation_reason.as_deref().unwrap_or("Sin razón especificada")
            );
        } else {
            msg!(
                "VÁLIDA — Credencial: {} | Estudiante: {} | Institución: {} | Emitida: {}",
                credential.credential_id,
                credential.student_name,
                credential.institution,
                credential.issued_at
            );
        }
        Ok(())
    }
}

// ============================================================
//  CONTEXTOS (Accounts structs)
// ============================================================

#[derive(Accounts)]
#[instruction(name: String, country: String, website: String)]
pub struct InitializeInstitution<'info> {
    #[account(
        init,
        payer = admin,
        space = Institution::SIZE,
        seeds = [b"institution", admin.key().as_ref()],
        bump
    )]
    pub institution: Account<'info, Institution>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(credential_id: String)]
pub struct IssueCredential<'info> {
    #[account(
        init,
        payer = admin,
        space = Credential::SIZE,
        seeds = [
            b"credential",
            institution.key().as_ref(),
            credential_id.as_bytes()
        ],
        bump
    )]
    pub credential: Account<'info, Credential>,

    #[account(
        mut,
        seeds = [b"institution", admin.key().as_ref()],
        bump,
        has_one = admin @ CredentialError::Unauthorized
    )]
    pub institution: Account<'info, Institution>,

    #[account(mut)]
    pub admin: Signer<'info>,

    /// CHECK: Wallet del estudiante que recibirá la credencial
    pub student: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevokeCredential<'info> {
    #[account(mut)]
    pub credential: Account<'info, Credential>,

    #[account(
        seeds = [b"institution", admin.key().as_ref()],
        bump,
        has_one = admin @ CredentialError::Unauthorized
    )]
    pub institution: Account<'info, Institution>,

    #[account(mut)]
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct UpdateInstitution<'info> {
    #[account(
        mut,
        seeds = [b"institution", admin.key().as_ref()],
        bump,
        has_one = admin @ CredentialError::Unauthorized
    )]
    pub institution: Account<'info, Institution>,

    #[account(mut)]
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerifyCredential<'info> {
    pub credential: Account<'info, Credential>,
}

// ============================================================
//  ESTRUCTURAS DE DATOS ON-CHAIN
// ============================================================

#[account]
pub struct Institution {
    pub admin: Pubkey,              // 32
    pub name: String,               // 4 + 100
    pub country: String,            // 4 + 60
    pub website: String,            // 4 + 100
    pub credentials_issued: u64,    // 8
    pub is_active: bool,            // 1
    pub created_at: i64,            // 8
}

impl Institution {
    // discriminator (8) + admin (32) + name (4+100) + country (4+60)
    // + website (4+100) + credentials_issued (8) + is_active (1) + created_at (8)
    pub const SIZE: usize = 8 + 32 + 104 + 64 + 104 + 8 + 1 + 8 + 64; // +64 padding
}

#[account]
pub struct Credential {
    pub credential_type: CredentialType,        // 1
    pub credential_id: String,                  // 4 + 64
    pub institution: Pubkey,                    // 32
    pub student_name: String,                   // 4 + 100
    pub student_wallet: Pubkey,                 // 32
    pub student_id: String,                     // 4 + 40
    pub issuer: Pubkey,                         // 32
    pub issued_at: i64,                         // 8
    pub is_revoked: bool,                       // 1
    pub revoked_at: Option<i64>,                // 1 + 8
    pub revocation_reason: Option<String>,      // 1 + 4 + 200
    pub metadata: CredentialMetadata,           // variable ~512
}

impl Credential {
    pub const SIZE: usize = 8    // discriminator
        + 1                      // credential_type
        + 68                     // credential_id
        + 32                     // institution
        + 104                    // student_name
        + 32                     // student_wallet
        + 44                     // student_id
        + 32                     // issuer
        + 8                      // issued_at
        + 1                      // is_revoked
        + 9                      // revoked_at (option)
        + 205                    // revocation_reason (option)
        + 600;                   // metadata + padding
}

// ============================================================
//  TIPOS ENUMERADOS
// ============================================================

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum CredentialType {
    Diploma,
    CourseCertificate,
    SkillBadge,
    AcademicTranscript,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum SkillLevel {
    Beginner,
    Intermediate,
    Advanced,
    Expert,
}

// ============================================================
//  METADATOS ESPECÍFICOS POR TIPO
// ============================================================

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum CredentialMetadata {
    Diploma(DiplomaData),
    CourseCertificate(CourseCertData),
    SkillBadge(SkillBadgeData),
    AcademicTranscript(TranscriptData),
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct DiplomaData {
    pub degree: String,           // "Licenciatura en Sistemas"
    pub major: String,            // "Ingeniería de Software"
    pub graduation_date: i64,
    pub gpa: Option<f32>,
    pub ipfs_hash: String,        // PDF del diploma
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct CourseCertData {
    pub course_name: String,
    pub course_code: String,
    pub duration_hours: u32,
    pub completion_date: i64,
    pub grade: String,
    pub ipfs_hash: String,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct SkillBadgeData {
    pub skill_name: String,
    pub skill_level: SkillLevel,
    pub description: String,
    pub awarded_date: i64,
    pub badge_image_uri: String,  // URI de la imagen del badge
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct TranscriptData {
    pub program: String,
    pub total_credits: u32,
    pub overall_gpa: f32,
    pub start_date: i64,
    pub end_date: i64,
    pub ipfs_hash: String,        // PDF del historial completo
    pub transcript_hash: String,  // SHA-256 del documento (integridad)
}

// ============================================================
//  EVENTOS
// ============================================================

#[event]
pub struct InstitutionCreated {
    pub institution: Pubkey,
    pub admin: Pubkey,
    pub name: String,
}

#[event]
pub struct CredentialIssued {
    pub credential_id: String,
    pub credential_type: CredentialType,
    pub institution: Pubkey,
    pub student: Pubkey,
    pub student_name: String,
    pub issued_at: i64,
}

#[event]
pub struct CredentialRevoked {
    pub credential: Pubkey,
    pub credential_id: String,
    pub reason: String,
    pub revoked_at: i64,
}

// ============================================================
//  ERRORES PERSONALIZADOS
// ============================================================

#[error_code]
pub enum CredentialError {
    #[msg("El nombre excede el máximo de 100 caracteres")]
    NameTooLong,
    #[msg("Campo excede la longitud máxima permitida")]
    FieldTooLong,
    #[msg("Solo el administrador de la institución puede realizar esta acción")]
    Unauthorized,
    #[msg("La institución no está activa")]
    InstitutionInactive,
    #[msg("La credencial ya fue revocada")]
    AlreadyRevoked,
    #[msg("La credencial no pertenece a esta institución")]
    WrongInstitution,
    #[msg("Overflow aritmético")]
    Overflow,
    #[msg("GPA debe estar entre 0.0 y 4.0")]
    InvalidGpa,
    #[msg("El ID del estudiante no puede estar vacío")]
    EmptyStudentId,
    #[msg("El ID de la credencial no puede estar vacío")]
    EmptyCredentialId,
}

// ============================================================
//  FUNCIONES AUXILIARES PRIVADAS
// ============================================================

fn require_institution_active(institution: &Institution) -> Result<()> {
    require!(institution.is_active, CredentialError::InstitutionInactive);
    Ok(())
}

fn validate_credential_fields(
    credential_id: &str,
    student_name: &str,
    student_id: &str,
) -> Result<()> {
    require!(!credential_id.is_empty(), CredentialError::EmptyCredentialId);
    require!(!student_id.is_empty(), CredentialError::EmptyStudentId);
    require!(credential_id.len() <= 64, CredentialError::FieldTooLong);
    require!(student_name.len() <= 100, CredentialError::FieldTooLong);
    require!(student_id.len() <= 40, CredentialError::FieldTooLong);
    Ok(())
}
