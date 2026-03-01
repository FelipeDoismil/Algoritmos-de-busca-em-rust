use std::time::Instant;

fn busca_sequencial_simples(vetor: &[String], alvo: &str) -> (Option<usize>, usize, usize) {
    let mut operacoes = 0; 
    let mut contador = 0;
    let mut resultado = None; 

    for i in 0..vetor.len() {
         operacoes += 1; 
         if vetor[i] == alvo {
             resultado = Some(i);

             contador += 1;
         }
    }
    
    (resultado, operacoes, contador)

}


fn busca_sequencial_interrompida(vetor: &[String], alvo: &str) -> (Option<usize>,usize) {
    let mut operacoes = 0;
    for i in 0..vetor.len(){
         operacoes += 1;
         if vetor[i] == alvo{
            return (Some(i), operacoes);
         }
    }

    (None, operacoes)
}


fn gerar_vetor(tamanho: usize) -> Vec<String> {
    (1..=tamanho as i32).map(|x| x.to_string()).collect()
}

fn busca_todas_posicoes(vetor: &Vec<String>, elemento: &str) -> (Vec<usize>, usize) {
    let mut posicoes = Vec::new();
    let mut operacoes = 0;

    for (indice, valor) in vetor.iter().enumerate() {
        operacoes += 1;

        if valor == elemento {
            posicoes.push(indice);
        }
    }

    (posicoes, operacoes)
}

fn executar_experimento(tamanho: usize, alvo: &str){
    let vetor = gerar_vetor(tamanho);

    println!("\n{}", "=".repeat(60));println!("\n{}", "=".repeat(60));
    println!("Tamanho do vetor: {}", tamanho);
    println!("Elemento procurado: {}", alvo);
    println!("{}", "-".repeat(60));

    let inicio = Instant::now();
    let (resultado1, ops1, cont1) = busca_sequencial_simples(&vetor, alvo); 
    let tempo1 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL SIMPLES:");
    println!("   Resultado: {:?}", resultado1);
    println!("   Operações: {}", ops1);
    println!("   Tempo: {:?}", tempo1);
    println!("   Ocorrências: {}", cont1);

    let inicio = Instant::now();
    let (resultado2, ops2) = busca_sequencial_interrompida(&vetor, alvo);
    let tempo2 = inicio.elapsed();

    println!("\n📌 BUSCA SEQUENCIAL COM INTERRUPÇÃO:");
    println!("   Resultado: {:?}", resultado2); 
    println!("   Operações: {}", ops2);
    println!("   Tempo: {:?}", tempo2);
    println!("   Ocorrências: {}", cont1); 

    println!("\n📊 ANÁLISE COMPARATIVA:");
    println!("   Diferença de operações: {} operações", ops1.saturating_sub(ops2)); 

    if tempo1 > tempo2{
        println!("   Algoritmo com interrupção foi mais rápido");
    }  else if tempo2 > tempo1{
        println!("   Algoritmo simples foi mais rápido (provavelmente devido à variação)");
    } else{
        println!("   Tempos praticamente iguais");
    }

    println!("{}", "=".repeat(60));
}

fn main() {
    println!("\n🔬 EXPERIMENTO: COMPARAÇÃO DE ALGORITMOS DE BUSCA\n");
    println!("\n🎯 CENÁRIO 1: Elemento no início (melhor caso para interrupção)");

    executar_experimento(1_000, "5");
    executar_experimento(100_000, "5");
    executar_experimento(1_000_000, "5");

    println!("\n\n🎯 CENÁRIO 2: Elemento no meio do vetor");
    executar_experimento(1_000, "5"); 
    executar_experimento(100_000, "5");
    executar_experimento(1_000_000, "5");

    println!("\n\n🎯 CENÁRIO 2: Elemento no meio do vetor");
    executar_experimento(1_000, "500");
    executar_experimento(100_000, "50_000");
    executar_experimento(1_000_000, "500_000");

    println!("\n\n🎯 CENÁRIO 3: Elemento no final (pior caso)"); 
    executar_experimento(1_000, "1_000");
    executar_experimento(100_000, "100_000");
    executar_experimento(1_000_000, "1_000_000");

    println!("\n\n🎯 CENÁRIO 4: Elemento não existe no vetor");
    executar_experimento(1_000, "-1");
    executar_experimento(100_000, "-1");
    executar_experimento(1_000_000, "-1");

    println!("\n\n✅ Experimento concluído!\n");
}