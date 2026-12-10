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

export default function ContasReceber(props: Props) {
    return (
        <FinancialTitlesPage
            {...props}
            mode="receber"
            basePath="/financeiro/contas-receber"
            pageTitle="Contas a receber"
            pageDescription="Controle receitas futuras, parcelas mensais, vencimentos e recebimentos parciais ou integrais."
            counterpartyLabel="Cliente / Pagador"
            newButtonLabel="Nova conta a receber"
            settleActionLabel="Receber"
            paidLabel="Recebido"
        />
    );
}
