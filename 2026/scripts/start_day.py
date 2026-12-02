import sys
from pathlib import Path

day = sys.argv[1]
template = Path('scripts/template.rs')
target = Path(f'src/bin/day{day}.rs')
data = Path(f'inputs/day{day}.txt')

with open(template, 'r') as input_file, open(target, 'w') as output_file:
    content = input_file.read().replace('DayXY', f'Day{day}').replace('dayXY', f'day{day}')
    output_file.write(content)

with open(data, 'w') as f:
    pass
