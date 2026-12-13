# ADR-002 — Smart home e gateway residencial

Status: aceito em 2026-12-13 (aprovação da Fase 0)

## Contexto

Controlar a casa de fora exige um componente sempre ligado na residência, sem
expor portas domésticas à internet e sem reinventar protocolos de automação.

## Decisão

Home Assistant é a integração residencial prioritária e pode atuar como
controlador central, sem ser dependência obrigatória. O Home Gateway do
AGENTFLOW mantém um canal seguro de saída para um broker substituível,
valida identidade, escopo, validade e anti-replay de cada comando, executa
pela integração local e só reporta sucesso com estado real confirmado.
Protocolos como Matter, Zigbee e Z-Wave entram primeiro via hubs.

## Consequências

- Controle remoto não depende do celular estar no Wi-Fi de casa, mas depende
  de gateway ligado e internet residencial — limitação declarada ao usuário.
- Automações locais continuam sem internet; o remoto degrada com clareza.
- Pilhas próprias de protocolo ficam fora do escopo inicial.
