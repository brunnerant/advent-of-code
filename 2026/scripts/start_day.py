import sys
from pathlib import Path

num = int(sys.argv[1])
day = f'{num:02}'
template = Path('scripts/template.rs')
target = Path(f'src/days/day{day}.rs')
data = Path(f'inputs/day{day}.txt')

if target.exists():
    sys.exit(f'{target} already exists')

# Create the day's source file from the template.
content = template.read_text().replace('DayXY', f'Day{day}').replace('dayXY', f'day{day}')
target.write_text(content)

# Create an empty input file, keeping any existing one.
if not data.exists():
    data.write_text('')
