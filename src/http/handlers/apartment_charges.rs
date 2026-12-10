use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::http::handlers::apartment_exits::active_stay;
use crate::models::{Apartment, ApartmentStatus, Product, StockMovement, StockMovementKind};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreApartmentCharge {
    #[validate(
        required.message("Selecione o produto."),
        exists(Product::id).message("Selecione um produto válido."),
    )]
    product_id: u64,
    #[validate(required.message("Informe a quantidade."), min_value(0).message("A quantidade não pode ser negativa."))]
    quantidade: Decimal,
}

pub async fn store(apartment: Apartment, Valid(input): Valid<StoreApartmentCharge>) -> laravel::Result<Redirect> {
    if apartment.status != ApartmentStatus::Ocupado {
        return Err(InvalidInput::new()
            .with("lancamento", "Lançamento só é permitido com o apartamento ocupado.")
            .into());
    }
    if input.quantidade <= Decimal::from(0) {
        return Err(InvalidInput::new()
            .with("quantidade", "Informe uma quantidade maior que zero.")
            .into());
    }

    let mut stay = active_stay(apartment.id).await.map_err(|_| {
        laravel::Error::from(InvalidInput::new().with("lancamento", "Não há entrada em aberto neste apartamento."))
    })?;

    laravel::db::transaction(async |_| {
        let mut product = Product::query()
            .lock_for_update()
            .find(input.product_id)
            .await?
            .ok_or_else(|| InvalidInput::new().with("product_id", "Selecione um produto válido."))?;
        if !product.ativo {
            return Err(InvalidInput::new().with("product_id", "O produto está inativo.").into());
        }
        if product.estoque_atual < input.quantidade {
            return Err(InvalidInput::new().with("quantidade", "Estoque insuficiente.").into());
        }

        let quantidade = input.quantidade.clone().round(3);
        let valor_unitario = product.preco.clone().round(2);
        let valor_total = (valor_unitario.clone() * quantidade.clone()).round(2);
        let estoque_atual = (product.estoque_atual.clone() - quantidade.clone()).round(3);
        let saldo_anterior = product.estoque_atual.clone();
        update!(product {
            estoque_atual: estoque_atual.clone()
        })
        .await?;
        create!(StockMovement {
            product_id: product.id,
            supplier_id: None,
            tipo: StockMovementKind::Consumo,
            quantidade: (quantidade.clone() * Decimal::from(-1)).round(3),
            saldo_anterior,
            saldo_posterior: estoque_atual.clone(),
            valor_unitario: None,
            observacao: Some("Consumo lançado em apartamento".to_owned()),
        })
        .await?;
        create!(crate::models::ApartmentCharge {
            apartment_stay_id: stay.id,
            product_id: product.id,
            quantidade,
            valor_unitario,
            valor_total: valor_total.clone(),
        })
        .await?;

        let valor_lancamentos = (stay.valor_lancamentos.clone() + valor_total).round(2);
        let total = (stay.valor_diaria.clone() + valor_lancamentos.clone()).round(2);
        update!(stay {
            valor_lancamentos,
            valor_total: total,
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/apartamentos").with("status", "Lançamento registrado."))
}
