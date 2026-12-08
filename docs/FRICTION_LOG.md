# Friction log do Caatinga

Registro do que travou ao usar o Caatinga 3.14.1 neste projeto: o que aconteceu, quanto tempo custou e como resolvi.

| # | O que travou | Tempo | Como resolvi |
|---|---|---|---|
| 1 | O primeiro `ctg doctor` sai "blocked" num projeto novo, só por não existir `caatinga.artifacts.json`, e sugere `ctg init` mesmo com o `caatinga.config.ts` já escrito ([`doctor-primeiro.txt`](evidencias/doctor-primeiro.txt)). | 5 min | O arquivo nasce no primeiro `ctg deploy`; o doctor final fica verde. |
| 2 | O Caatinga não cria nem conhece o contrato do ativo da Stellar (SAC): não há tipo de contrato "ativo" no `caatinga.config.ts`, e o `postDeploy` só chama contratos do grafo. | 20 min | O SAC é criado pelo Stellar CLI em [`scripts/ativo.sh`](../scripts/ativo.sh) e entra no grafo pelo endereço, nos argumentos do construtor; a autorização do saldo do roteador no SAC é um passo do script de implantação. |
| 3 | `ctg estimate` só estima o custo de implantar (`estimate deploy`) e de verificar provas ZK; não há estimativa de chamada de contrato. | 10 min | Os custos das operações vêm da simulação e da taxa cobrada de verdade na testnet ([`CUSTOS.md`](CUSTOS.md)). |
| 4 | `ctg upgrade` sempre chama `upgrade(new_wasm_hash)`. O nome do método e o do parâmetro existem como opção na `@caatinga/core` (`upgradeMethod`, `wasmArg`), mas nem o CLI nem o `caatinga.config.ts` os expõem, então um contrato com o parâmetro em português não atualiza. | 15 min | O `upgrade` do contrato de regras usa o nome `new_wasm_hash`. |
| 5 | O `ctg deploy` recusa começar sem o `caatinga.artifacts.json` ("Run ctg init"), mesmo num projeto já configurado, em vez de criar o arquivo vazio. | 5 min | [`scripts/implantar.sh`](../scripts/implantar.sh) cria o arquivo mínimo (projeto, rede testnet vazia, versão 2) quando ele não existe. |
| 6 | Cada deploy e o doctor avisam que a `@stellar/stellar-sdk` 17.5.0 instalada é mais nova que a testada (16.0.1) e que os bindings podem mudar. | 5 min | Bindings conferidos pelo `ctg status --strict` (fresh) depois de cada deploy; aviso registrado. |
