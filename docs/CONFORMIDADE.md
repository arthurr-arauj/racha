# Conformidade, premissas e riscos

O Racha é um protótipo do split payment da CBS e do IBS na testnet da Stellar, sem dinheiro de verdade. Este documento diz o que ele modela da lei, o que simplifica e o que assume, e quais riscos uma versão de produção teria de tratar. Situação legal pesquisada em 8/12/2026; as fontes estão no fim.

## O que a lei diz e o que o Racha faz

| Norma | O que diz | No Racha |
|---|---|---|
| LC 214/2025, art. 31 | Os PSPs separam o IBS e a CBS e os recolhem no momento da liquidação financeira da operação. | O roteador (`racha`) faz o papel do PSP: na `liquidar`, separa o imposto e o envia à Receita (CBS) e ao Comitê Gestor (IBS), na mesma transação que paga o fornecedor. |
| Art. 32 (procedimento padrão) | Antes de liberar o dinheiro ao fornecedor, o PSP consulta o sistema da Receita e do Comitê Gestor e retém a diferença entre os débitos destacados no documento fiscal e o que deles já foi extinto (§3º). | A `liquidar` chama a `apuracao.extinguir`, que usa o crédito disponível do fornecedor para extinguir parte do débito; o roteador retém só o que sobra. Usar todo o crédito disponível, na hora, é uma premissa do protótipo (ver Premissas). |
| Art. 34, I e II | A segregação e o recolhimento acontecem na data da liquidação financeira da transação de pagamento (I); no pagamento parcelado pelo fornecedor, proporcionalmente, na liquidação de cada parcela (II). | As partes pagas ficam custodiadas no roteador e nada vai ao fornecedor antes da quitação: a liquidação financeira é uma só, na `liquidar`, e a segregação acontece nela, sobre o total. O Racha não repassa parcela a parcela; um arranjo que repassasse cada parte ao fornecedor teria de segregar o imposto proporcional em cada uma (II). Ver a premissa da custódia. |
| Art. 32, §4º | Se a consulta não for possível, o PSP retém o valor cheio e o excesso volta ao fornecedor em até 3 dias úteis. | Não modelado: se a apuração recusa, a liquidação inteira falha e pode ser repetida (`ApuracaoRecusou`). |
| Art. 33 (procedimento simplificado) | Opcional; retenção de um percentual fixo; não gera crédito ao comprador (§7º). | Não modelado. |
| Arts. 27 e 47 | O split é uma das formas de extinguir o débito; o comprador do regime regular só apropria o crédito quando o débito do fornecedor é extinto. | O crédito do comprador nasce na `extinguir`, com o imposto inteiro da nota, na mesma transação da liquidação. Antes disso não há crédito, nem com a nota paga. O protótipo dá o crédito a todo comprador (ver Premissas). |
| Art. 125 e Anexo I | Alíquota zero na Cesta Básica Nacional. | Categoria `Zero`. |
| Art. 128 | Redução de 60% para alimentos, medicamentos, saúde, educação e outros. | Categoria `Reduzida60`: 40% das alíquotas cheias, arredondado para baixo. |
| Arts. 343 e 346; ADCT art. 125 | Em 2026, CBS de 0,9% e IBS de 0,1%. | Alíquotas da versão 1 das `regras`. |
| Art. 348 | Em 2026, o recolhimento é dispensado para quem cumpre as obrigações acessórias (§1º), o valor recolhido compensa PIS/Cofins (I) e as alíquotas não valem para o Simples (III, c). | **Não modelado**: em 2026 não há split nem crédito de verdade. A demonstração usa as alíquotas de 2026 só para simular o regime definitivo, com dinheiro indo à Receita e crédito em cadeia. |
| Art. 344 (IBS) e art. 347 (CBS); ADCT art. 127 | Em 2027, IBS de 0,1% (0,05% estadual e 0,05% municipal) e CBS igual à alíquota de referência menos 0,1 ponto. A referência é fixada por resolução do Senado e arredondada ao décimo de ponto (art. 349, §14). | Versão 2 das `regras`: IBS 0,1% e CBS 11,2%: a referência calculada pelo TCU em 28/10/2026 (11,3468%, arredondada para 11,3%) menos 0,1 ponto. **Ilustrativa**: o Senado fixa o valor até 15/12/2026. Se sair diferente, a troca é um `ctg upgrade`. |

O cronograma do split ainda é preliminar: os testes de integração com os PSPs começaram em 15/10/2026; a primeira fase prevista é entre empresas (CNPJ dos dois lados), facultativa para quem paga, por boleto, Pix e transferências; a Receita fala no segundo semestre de 2027. O Racha modela essa primeira fase: B2B, com cobrança emitida por quem recebe, como no Pix dinâmico e no boleto.

## Premissas

- **O PSP é o roteador.** A conta que implanta não administra nada; o fisco autoriza o roteador na apuração (`autorizar_psp`) e pode desligá-lo (`revogar_psp`); o roteador não tem administrador nem função de atualização.
- **O fisco é uma conta.** `regras` e `apuracao` têm um administrador, a conta `fisco`, que muda alíquotas e autoriza PSPs, e que pode passar a administração a outra conta (`trocar_admin`, com a assinatura das duas). Em produção seriam a Receita e o Comitê Gestor, com chaves sob custódia institucional e várias assinaturas.
- **O fornecedor responde pela nota.** Ele escolhe a categoria ao emitir; o roteador só aplica a alíquota da categoria. Classificar errado é fraude do fornecedor, apurável pela nota; quem paga não tem como reduzir o imposto.
- **A nota é identificada pelo hash da chave de acesso.** O contrato não confere a NF-e com a Sefaz; só impede que o mesmo fornecedor tenha duas cobranças vivas (em aberto, quitadas ou liquidadas) para a mesma nota. A unicidade é por fornecedor: quem conhece a chave de uma nota alheia (ela está no DANFE) não consegue bloqueá-la emitindo antes.
- **O cadastro é a autorização do emissor.** O TREAL exige autorização (AUTH_REQUIRED) para cada conta, e o emissor pode retirá-la (AUTH_REVOCABLE): é como o PSP conhece o cliente. Quem não está autorizado não recebe; a liquidação espera.
- **Arredondamento.** Imposto calculado em partes por milhão e arredondado para baixo, no stroop (7 casas): o comprador paga até 1 stroop a menos por tributo e por nota, e o fornecedor recebe o valor exato.
- **Pagamento quitado é final por 7 dias.** O comprador paga até o vencimento, que fica a no máximo 180 dias da emissão. Quitada a cobrança, qualquer um (o fornecedor, o PSP) tem 7 dias para liquidá-la. Se ninguém liquidar nesse prazo (por exemplo, porque o fornecedor está sem autorização do emissor), o comprador pode desfazê-la e receber tudo de volta, seja qual for o vencimento. O contrato não verifica se a liquidação era possível: vale o prazo.
- **Liquidada é final.** Depois da liquidação, o dinheiro já foi ao fornecedor e ao Fisco e o crédito já foi lançado. Devolução de mercadoria ou cancelamento da NF-e depois disso ficam fora do protótipo: seriam ajustes na apuração (débito do fornecedor e crédito do comprador), não no roteador.
- **Custódia até a quitação.** Pagar em partes não é o parcelamento do art. 34, II: as partes ficam guardadas no roteador, como numa conta de garantia, e só a quitação libera a liquidação financeira ao fornecedor, com a segregação sobre o total. Numa cobrança parcial, o dinheiro do comprador fica preso até o vencimento (no máximo 180 dias), ou até o fornecedor cancelar.
- **Imposto "por fora".** O valor da operação não inclui o IBS e a CBS; o total da cobrança é valor mais imposto.
- **Compensação automática com todo o crédito disponível.** A lei manda o PSP reter a diferença entre os débitos destacados e as parcelas deles já extintas (art. 32, §3º). O Racha supõe que a apuração extingue na hora, com todo o crédito disponível do fornecedor, tributo por tributo, até o imposto da nota. É uma interpretação do protótipo, não o texto da lei: a regulamentação pode deixar o fornecedor escolher quanto crédito usar, ou fazer o encontro de contas no fim do período. Isso mudaria a `extinguir`, não o roteador.
- **Todo comprador ganha crédito.** O protótipo supõe que as empresas estão no regime regular e compram para a própria atividade. Ele não modela compradores fora do regime regular nem as vedações ao crédito (por exemplo, bens de uso e consumo pessoal): todo comprador recebe como crédito o imposto inteiro da nota liquidada.
- **Nota cancelada pode ser cobrada de novo.** O cancelamento devolve o que foi pago e libera a nota para uma cobrança nova do mesmo fornecedor (com outro vencimento, por exemplo). Uma nota com cobrança em aberto, quitada ou liquidada não é cobrada de novo.

## Riscos

| Risco | Impacto | No protótipo | Em produção |
|---|---|---|---|
| Dados comerciais num ledger público | Valores, partes (endereços) e o hash da NF-e de cada cobrança ficam visíveis para qualquer um. Com o tempo, endereços podem ser ligados a CNPJs, o que expõe preços e fornecedores. | Aceito: testnet, dados fictícios. | Guardar fora da rede os dados da nota e publicar só compromissos; contas por PSP em vez de por empresa; avaliar privacidade (por exemplo, provas de conhecimento zero ou uma rede permissionada). Exige análise de LGPD e de sigilo fiscal (CTN, art. 198). |
| Chave do fisco | Quem tiver a chave muda alíquotas e autoriza PSPs. | Uma conta de teste. | Multiassinatura, chaves em HSM, mudança de alíquota com prazo e aviso. |
| Alíquota de 2027 ainda não oficial | Cobranças emitidas com a alíquota ilustrativa ficariam erradas. | Documentado; a troca é um `ctg upgrade`. | Atualizar quando a resolução sair; cada cobrança guarda a alíquota usada, o que permite conferir. |
| Emissor revoga a autorização de quem já pagou | A devolução de um cancelamento falha até o emissor autorizar de novo. | O cancelamento falha inteiro e nada muda: o dinheiro continua guardado e a cobrança, como estava (`devolucao_recusada_nao_muda_nada`). | Regra do arranjo de pagamento para revogação com saldo pendente. |
| Emissor suspende o próprio roteador | Com o saldo do roteador suspenso no TREAL (AUTH_REVOCABLE), nenhum pagamento, liquidação ou devolução passa: todas as cobranças em aberto ficam congeladas, com o dinheiro guardado, até o emissor autorizar de novo. | Documentado e testado: nada entra nem sai e nenhuma cobrança muda; liberado o roteador, tudo segue (`roteador_suspenso_congela_sem_mudar_nada`). O emissor é uma conta de teste. | Regra do arranjo e supervisão do emissor: suspender um PSP com saldo de clientes exigiria ordem formal e prazo para a devolução. |
| Fornecedor que nunca é autorizado | A cobrança quitada não liquida. | O fornecedor cancela, ou o comprador, 7 dias depois da quitação, seja qual for o vencimento; o dinheiro volta (`quitada_que_nao_liquida_pode_ser_cancelada`, `quitada_parada_volta_em_7_dias_mesmo_com_vencimento_longe`). | Devolução automática no fim do prazo. |
| Contratos | Erro de código move dinheiro errado. | 56 testes (mais 5 das alíquotas de 2027), inclusive de autorização entre contratos, de falhas do ativo (também no meio da liquidação e com o roteador suspenso), de uma apuração defeituosa e dos prazos no segundo exato; roteador sem atualização; o fisco pode revogar um roteador com defeito na apuração. | Auditoria externa, testes de mutação, limites por transação. |
| PSP autorizado por engano | A apuração confia em qualquer PSP que o fisco autorizou: uma conta comum autorizada por engano lançaria crédito sem pagamento nenhum. | O fisco autoriza só o roteador do grafo, pelo `ctg wire`, e o smoke confere `e_psp(racha)`. | Autorizar só contratos com o hash de código aprovado, depois de revisão, e revisar a lista de PSPs periodicamente. |
| Cobrança falsa emitida contra o comprador | Um golpista emite uma cobrança contra o comprador e manda o número dela como se fosse a do fornecedor de verdade. | O comprador paga informando o fornecedor e a nota, e a cobrança que não bate é recusada (`CobrancaDiferente`, `pagar_confere_o_fornecedor_e_a_nota`): a assinatura dele mostra a quem paga. | Carteiras que mostram a cobrança (`cobranca(id)`) antes da assinatura; cadastro dos fornecedores no PSP. |
| Taxas da rede | O custo da liquidação recai sobre quem a pede. | Medido em [`CUSTOS.md`](CUSTOS.md): na testnet, de R$ 0,11 a R$ 0,14 por nota; na rede principal, pela estimativa feita com a configuração das duas redes, de R$ 0,10 a R$ 0,12 (lá o aluguel por KB é menor e o prazo mínimo de uma entrada nova, maior). | PSP patrocina as taxas (fee bump) e repassa como tarifa. |

## O que não é

O Racha não é um sistema da Receita, não substitui a emissão da NF-e e não foi validado por nenhum órgão. É uma demonstração de que a regra de divisão e de crédito do split payment cabe em contratos públicos e verificáveis, com um ativo regulado pelo emissor.

## Fontes

- LC 214/2025, compilada: https://www.planalto.gov.br/ccivil_03/leis/lcp/lcp214.htm
- EC 132/2023: https://www.planalto.gov.br/ccivil_03/constituicao/emendas/emc/emc132.htm
- Decreto 12.955/2026 (instrumentos de pagamento): https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2026/decreto/d12955.htm
- Receita Federal, testes com PSPs a partir de 15/10/2026: https://www.gov.br/receitafederal/pt-br/assuntos/noticias/2026/setembro/comunicado-5
- CGIBS, minuta do manual de operações do split payment (jun/2026): https://www.cgibs.gov.br/upload/arquivos/202606/30145925-minuta-split-payment-manual-de-operacoes.pdf
- Calendário preliminar do setor financeiro (Portal da Reforma Tributária, 10/11/2026): https://www.reformatributaria.com/tecnologia/financeiras-preveem-piloto-do-split-em-marco-e-fase-definitiva-em-outubro-de-2027-leia-o-cronograma/
- TCU, cálculo da CBS de 2027: https://sites.tcu.gov.br/reforma-tributaria/visao-cbs-2027.html
- Agência Senado, pauta da CAE de 8/12/2026: https://www12.senado.leg.br/noticias/materias/2026/12/04/calculo-da-aliquota-da-cbs-e-emprestimos-externos-estao-na-pauta-da-cae
