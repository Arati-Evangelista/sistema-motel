import FinancialTitlesPage, {
    type CategoryOption,
    type InstallmentRow,
    type Pagination,
    type SupplierOption,
    type TitleFiltersState,
    type TitleSummary,
} from '@/components/FinancialTitlesPage';

interface Props {
    installments: InstallmentRow[];
    pagination: Pagination;
    summary: TitleSummary;
    categories: CategoryOption[];
    suppliers: SupplierOption[];
    hasOpenRegister: boolean;
    today: string;
    filters: TitleFiltersState;
}

export default function ContasPagar(props: Props) {
    return (
        <FinancialTitlesPage
            {...props}
            mode="pagar"
            basePath="/financeiro/contas-pagar"
            pageTitle="Contas a pagar"
            pageDescription="Gerencie despesas parceladas, compras de estoque, vencimentos e baixas parciais ou totais."
            counterpartyLabel="Fornecedor"
            newButtonLabel="Nova conta a pagar"
            settleActionLabel="Pagar"
            paidLabel="Pago"
        />
    );
}
