# Conformidade, premissas e riscos

O Racha é um protótipo do split payment da CBS e do IBS (LC 214/2025, arts. 31 a 35) na testnet da Stellar, sem dinheiro de verdade. Esta é a página curta; a leitura artigo por artigo, com as citações, o cronograma e as fontes, está em [`LEI.md`](LEI.md). Lei conferida na versão compilada até a LC 227/2026; situação de 9/12/2026.

## O que o Racha faz da lei

| Norma (LC 214/2025) | No Racha |
|---|---|
| Arts. 31 e 32, §3º: o PSP segrega o IBS e a CBS na liquidação financeira, descontado o débito já extinto. | A `liquidar` consulta a `apuracao`, que compensa o crédito do fornecedor, e envia o resto à Receita (CBS) e ao Comitê Gestor (IBS), na mesma transação que paga o fornecedor. |
| Art. 31, §1º-A, II: transação iniciada pelo recebedor, que define o valor; o pagamento pode ser "ainda que parcial". | A cobrança: o fornecedor a emite, e o comprador paga de uma vez ou em partes. |
| Art. 32, §1º, I e II: a vinculação à operação e os valores do IBS e da CBS chegam ao PSP. | O hash da chave de acesso da NF-e e o imposto de cada item, conferido com as alíquotas do ano da nota (meio centavo de tolerância por item, o arredondamento da NF-e). |
| Art. 47: o comprador apropria o crédito quando o débito se extingue, IBS e CBS separados. | O crédito nasce na `extinguir`, na transação da liquidação, tributo por tributo. |
| Arts. 125 e 128: alíquota zero e redução de 60%. | Categorias `Zero` e `Reduzida60`. |
| Arts. 343 a 349: 2026 (CBS 0,9%, IBS 0,1%) e 2027 (IBS de 0,05% estadual e 0,05% municipal; CBS da União, que sem lei específica é a referência do Senado (art. 14, §3º), menos 0,1 ponto). | Tabela das `regras` por ano; 2027 chega por `ctg upgrade`. |
| Art. 32, §4º (sem a consulta, o PSP recolhe o débito cheio) e art. 33 (procedimento simplificado). | Não modelados. |

## Desvios declarados

1. **Imputação do crédito (art. 27, parágrafo único, I).** A lei imputa a compensação aos débitos do período em ordem cronológica; o Racha usa o crédito do fornecedor contra a nota que está sendo liquidada. Os dois coincidem quando as notas são liquidadas na ordem em que foram emitidas.
2. **O ano pela data de emissão (art. 10).** As alíquotas são as do fato gerador; o Racha usa o dhEmi da NF-e, no fuso dela, que coincide nas vendas de bens. Ficam de fora o serviço que atravessa o ano, a execução continuada e o pagamento antecipado.
3. **Custódia até a quitação (art. 34, II).** As partes pagas ficam no roteador, e a segregação é uma só, na quitação, para não recolher o imposto de uma parte que ainda pode voltar ao comprador. Outra leitura (art. 31, §1º-A, II, "ainda que parcial") segregaria cada parte.
4. **2026 sem a dispensa (art. 348).** A demonstração usa as alíquotas de 2026 como se o regime já fosse o definitivo.
5. **A tabela é por ano (art. 349).** A CBS de 2027 é 10,4%: a referência de 10,5% que o plenário do Senado aprovou em 9/12/2026 (PRS 76/2026, que segue para promulgação) menos 0,1 ponto. As `regras` do grafo do README passaram a ela no mesmo dia, por `ctg upgrade` ([registro](evidencias/grafo/upgrade-senado.log)); antes, usavam o cálculo do TCU (11,3%, CBS de 11,2%). Uma alíquota que mudasse no meio do ano (§2º) pediria vigência por mês e um roteador novo. Trocar a tabela de um ano já em curso também barra as notas desse ano destacadas pela tabela anterior, inclusive a cancelada que voltaria igual (o roteador confere a reemissão de novo): em produção, a reemissão copiaria o imposto já conferido da cobrança cancelada.
6. **Crédito a todo comprador (arts. 47 e 57).** O protótipo supõe empresas do regime regular comprando para a própria atividade, sem as vedações.
7. **A base é o valor do item (art. 12, §2º).** O roteador confere o imposto sobre o valor de cada item e cobra o valor mais o imposto. A lei tira da base o IPI, os descontos incondicionais e, de 2026 a 2032, o ICMS, o ISS, o PIS e a Cofins: numa nota com esses tributos, o fornecedor declara como valor do item a base, e o resto do preço (o ICMS destacado, por exemplo) fica fora da cobrança, pago por outro meio. Em produção, a linha traria a base e o valor do item separados, a base conferida e o valor cobrado.

## Premissas

- **O PSP é o roteador**, sem administrador nem atualização; o fisco o autoriza na apuração e pode revogá-lo.
- **O fisco é uma conta** que administra `regras` e `apuracao`; em produção, multiassinatura da Receita e do Comitê Gestor.
- **O fornecedor responde pela nota**: itens, categoria, data, fuso e imposto. O roteador confere a conta de cada item, não a NF-e, e o evento da emissão publica tudo para o fisco cruzar com a nota autorizada.
- **A nota é o hash canônico da chave de acesso** (o SHA-256 dos 44 dígitos): uma cobrança viva por nota e por fornecedor; a nota cancelada volta só igual.
- **O cadastro é a autorização do emissor do TREAL** (obrigatória e revogável).
- **Prazos**: vencimento em até 180 dias. Quitada, a cobrança espera 7 dias pela liquidação; depois disso o comprador pode cancelá-la e reaver o pago (a devolução é uma chamada dele, não automática).
- **Imposto por fora, em centavos**; o pagamento aceita qualquer quantia até o que falta, inclusive fração de centavo.
- **O crédito é por endereço Stellar**, não por CNPJ.

## Riscos

| Risco | No protótipo | Em produção |
|---|---|---|
| Dados comerciais num ledger público; o hash da chave de acesso pode ser revertido por força bruta. | Aceito: testnet e dados fictícios. | Compromisso com sal determinado pela nota, dados fora da rede, análise de LGPD e de sigilo fiscal. |
| Chave do fisco. | Uma conta de teste. | Multiassinatura, HSM, mudança de alíquota com prazo e aviso. |
| Nota do ano novo declarada como do anterior, com alíquota menor. | Data, fuso e linhas ficam no evento, para o fisco cruzar com o dhEmi. | O PSP confere a chave com a Sefaz, e a janela entre a nota e a cobrança fica curta. |
| Emissor suspende o roteador ou quem já pagou. | A operação falha inteira e nada muda. | Regra do arranjo para suspensão com saldo de clientes. |
| Fornecedor nunca autorizado. | O comprador cancela 7 dias depois da quitação. | Devolução automática no fim do prazo. |
| Fisco fora do ar, roteador revogado ou conta da Receita suspensa por mais de 7 dias. | A liquidação espera; passados 7 dias da quitação, o comprador pode desfazer a cobrança, e o risco da indisponibilidade cai sobre o fornecedor. | Retenção do imposto cheio sem a consulta (art. 32, §4º), e desfazimento pelo comprador só quando o bloqueio é do fornecedor. |
| Cobrança falsa enviada ao comprador. | O pagamento informa o fornecedor e a nota (`CobrancaDiferente`). | Carteiras que mostram a cobrança antes da assinatura. |
| Erro de código. | 87 testes e mais 7, invariante com o livro de créditos, árvore de autorização, 111 mutações e o `cargo mutants` ([`TESTES.md`](TESTES.md)). | Auditoria externa e limites por transação. |
| Prazo de vida das entradas na rede. | O [`renovar.sh`](../scripts/renovar.sh), toda semana, renova os contratos, a autorização do roteador na apuração, o SAC, o saldo do roteador e as cobranças com dinheiro dentro ([registro](evidencias/grafo/renovacao-de-cobranca-viva.log)); o [painel](../scripts/painel.ts) acusa o que tem menos de 14 dias. A aberta sem pagamento não é renovada: se for ao arquivo, quem a tocar depois paga a restauração, e cobranças emitidas aos montes não custam aluguel ao PSP. | Job monitorado; o custo entra na tarifa do PSP. |
| Apuração e destinos sem atualização: um defeito na apuração ou outra conta da Receita exigem contratos novos. | Aceito: o roteador fixo é uma garantia para quem paga, e ele confere o que a apuração devolve. | Atualização com governança do fisco; destinos lidos de um contrato do fisco. |
| TREAL transferido direto ao roteador, fora de uma cobrança. | Fica parado no roteador, que não tem administrador; o [painel](../scripts/painel.ts) mostra o excedente como aviso (o saldo cobre o guardado). | Uma função do fisco para devolver o excedente à origem, ou um arranjo que recuse a transferência direta. |
| Concorrência: o contador fica na instância e o saldo no TREAL é um só. | Medido só no volume da demonstração. | Vários roteadores e ids derivados da nota. |
| Taxas da rede. | De R$ 0,14 a R$ 0,17 por nota na testnet ([`CUSTOS.md`](CUSTOS.md)). | O PSP patrocina as taxas (fee bump) e cobra uma tarifa. |

## O que não é

Não é um sistema da Receita, não emite NF-e e não foi validado por órgão nenhum. Demonstra que a divisão e o crédito do split payment cabem em contratos públicos e verificáveis, com um ativo regulado pelo emissor.
