# 10 — Decisão de licença open-source

A licença define o que a comunidade e empresas podem fazer com o código.
Trocar depois exige consentimento de todos os contribuidores — por isso a
decisão é agora, antes da primeira contribuição externa.

## Alternativas

| Licença | Permite uso comercial | Exige abrir derivados | Patentes | Consequência prática |
| --- | --- | --- | --- | --- |
| **Apache-2.0** | Sim | Não | Concessão expressa e retaliação | Adoção ampla, inclusive empresas; proteção de patente para contribuidores e usuários; exige manter avisos/NOTICE |
| MIT | Sim | Não | Silenciosa | Máxima simplicidade e adoção; sem cláusula de patente |
| MPL-2.0 | Sim | Só nos arquivos alterados | Concessão expressa | Meio-termo: melhorias no núcleo voltam, produtos ao redor podem ser fechados |
| AGPL-3.0 | Sim, com copyleft forte | Sim, inclusive uso via rede | Concessão expressa | Impede SaaS fechado sobre o código; afasta parte das empresas e complica lojas de aplicativos e licenciamento duplo |

## Recomendação

**Apache-2.0**, pelos objetivos declarados do projeto: comunidade ampla,
adoção por desenvolvedores e empresas, evolução por módulos e integrações.
A cláusula de patente protege quem contribui e quem usa, algo relevante num
projeto que pretende crescer por anos e receber código de muitas pessoas.

Complementos recomendados:

- **DCO (Developer Certificate of Origin)** nas contribuições, em vez de CLA
  pesado no início: o contribuidor certifica a origem do código com um
  `Signed-off-by`.
- **Política de marca separada**: a licença do código não concede a marca
  AGENTFLOW; forks devem usar outro nome. Isso exige primeiro verificar se a
  marca está disponível para registro.
- **Ativos de design**: imagens e identidade visual podem ter licença própria;
  conceitos gerados por IA (Stitch) devem ser substituídos ou validados antes
  de virarem identidade oficial.

Se a prioridade do mantenedor for impedir que empresas fechem derivados e
ofereçam o AGENTFLOW como serviço sem contribuir de volta, a escolha coerente
é AGPL-3.0 — aceitando menor adoção comercial. Essa é uma decisão de valores
do projeto, não apenas técnica.

> **Decisão registrada:** em 2026-12-13 o mantenedor aprovou a Fase 0 com
> licença **Apache-2.0**. `LICENSE` e `NOTICE` foram publicados na Fase 1,
> com DCO para contribuições e política de marca separada.
