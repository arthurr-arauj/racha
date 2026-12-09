# Confere que os três mutantes do ano_da_nota (contracts/racha/src/lib.rs) que o cargo mutants
# deixa vivos dão o mesmo ano que o código original em todos os dias de 1/1/1970 a 31/12/9999.
# O algoritmo ("civil from days", de Howard Hinnant) calcula o ano que começa em 1º de março e
# soma 1 em janeiro e fevereiro; os termos mutados corrigem os anos de século e o último dia do
# ciclo de 400 anos, e um erro deles de até um ano perto de 1º de março é compensado por esse
# ajuste (só o mês sairia errado, e a função devolve só o ano).
#
#   python3 docs/evidencias/cargo-mutants-ano.py
#   2932897 dias; diferenças: {'original': 0, '283:55 + por -': 0, '283:55 + por *': 0, '283:77 - por +': 0}
import datetime


def ano(dias, variante):
    d = dias + 719_468
    era = d // 146_097
    de = d % 146_097
    if variante == 'original':
        ano_da_era = (de - de // 1_460 + de // 36_524 - de // 146_096) // 365
    elif variante == '283:55 + por -':
        ano_da_era = (de - de // 1_460 - de // 36_524 - de // 146_096) // 365
    elif variante == '283:55 + por *':
        ano_da_era = (de - (de // 1_460) * de // 36_524 - de // 146_096) // 365
    elif variante == '283:77 - por +':
        ano_da_era = (de - de // 1_460 + de // 36_524 + de // 146_096) // 365
    dia_do_ano = de - (365 * ano_da_era + ano_da_era // 4 - ano_da_era // 100)
    m = 5 * dia_do_ano + 2
    mes_desde_marco = int(m / 153) if m < 0 else m // 153  # divisão inteira do Rust (trunca)
    return ano_da_era + era * 400 + (1 if mes_desde_marco >= 10 else 0)


variantes = ('original', '283:55 + por -', '283:55 + por *', '283:77 - por +')
diferencas = {v: 0 for v in variantes}
dia, data, fim = 0, datetime.date(1970, 1, 1), datetime.date(9999, 12, 31)
while True:
    for v in variantes:
        if ano(dia, v) != data.year:
            diferencas[v] += 1
    dia += 1
    if data == fim:
        break
    data += datetime.timedelta(days=1)
print(f"{dia} dias; diferenças: {diferencas}")
