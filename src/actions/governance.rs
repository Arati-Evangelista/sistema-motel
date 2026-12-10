use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::models::{GovernanceLog, GovernanceLogKind};

pub async fn open_log(
    apartment_id: u64,
    kind: GovernanceLogKind,
    user_id: Option<u64>,
    observacao: Option<String>,
) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    close_open_logs_at(apartment_id, now, user_id).await?;
    create!(GovernanceLog {
        apartment_id,
        tipo: kind,
        iniciado_em: now,
        iniciado_por: user_id,
        observacao,
    })
    .await?;
    Ok(())
}

pub async fn update_open_note(apartment_id: u64, observacao: Option<String>) -> laravel::Result<()> {
    let open = GovernanceLog::query()
        .filter(GovernanceLog::apartment_id.eq(apartment_id) & GovernanceLog::liberado_em.is_null())
        .get()
        .await?;
    for mut log in open {
        update!(log {
            observacao: observacao.clone(),
        })
        .await?;
    }
    Ok(())
}

pub async fn close_open_log(apartment_id: u64, user_id: Option<u64>) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    close_open_logs_at(apartment_id, now, user_id).await
}

pub fn elapsed_minutes(start: &Timestamp, end: &Timestamp) -> i32 {
    let seconds = end.as_second() - start.as_second();
    if seconds <= 0 { 0 } else { ((seconds + 30) / 60) as i32 }
}

async fn close_open_logs_at(apartment_id: u64, now: Timestamp, user_id: Option<u64>) -> laravel::Result<()> {
    let open = GovernanceLog::query()
        .filter(GovernanceLog::apartment_id.eq(apartment_id) & GovernanceLog::liberado_em.is_null())
        .get()
        .await?;

    for mut log in open {
        let minutes = elapsed_minutes(&log.iniciado_em, &now);
        update!(log {
            liberado_em: Some(now),
            duracao_minutos: Some(minutes),
            liberado_por: user_id,
        })
        .await?;
    }

    Ok(())
}
