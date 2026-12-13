//! Homologação (Fase 11): fluxo completo ponta a ponta com provedor
//! simulado identificado — proposta, política, aprovação, execução real em
//! pasta temporária, verificação e auditoria. Categorias que dependem de
//! hardware/contas reais ficam fora daqui e são relatadas separadamente.

use agentflow_agent_core::AgentCore;
use agentflow_ai_provider::MockProvider;
use agentflow_planner::Planner;

#[test]
fn fluxo_completo_listar_arquivos_com_aprovacao_e_auditoria() {
    let dir = std::env::temp_dir().join(format!("agentflow-homolog-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("nota.txt"), "conteudo de homologacao").unwrap();

    let core = AgentCore::open_in_memory().unwrap();
    core.add_memory("preferencia", "prefere respostas curtas")
        .unwrap();
    let mut planner = Planner::new();
    let plan = planner
        .propose(
            &core,
            &MockProvider,
            "liste os arquivos da pasta",
            dir.to_str().unwrap(),
        )
        .unwrap();
    assert_eq!(plan.tool_id, "files.list");
    assert!(planner.has_pending());

    let report = planner.approve_and_execute(&core, &MockProvider).unwrap();
    let text = report.result.to_string();
    assert!(text.contains("nota.txt"), "resultado: {text}");
    assert!(core.audit_count().unwrap() >= 2);
    assert_eq!(core.list_tasks(5).unwrap()[0].2, "verified");

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn kill_switch_bloqueia_proposta_e_chat() {
    let core = AgentCore::open_in_memory().unwrap();
    core.set_kill_switch(true).unwrap();
    let mut planner = Planner::new();
    assert!(planner
        .propose(&core, &MockProvider, "liste", "/tmp")
        .is_err());
    assert!(planner.chat(&core, &MockProvider, "ola").is_err());
}

#[test]
fn negacao_nao_executa_nada() {
    let core = AgentCore::open_in_memory().unwrap();
    let mut planner = Planner::new();
    planner
        .propose(&core, &MockProvider, "liste os arquivos", "/tmp")
        .unwrap();
    planner.deny(&core).unwrap();
    assert!(!planner.has_pending());
    assert_eq!(core.list_tasks(5).unwrap()[0].2, "denied");
}
