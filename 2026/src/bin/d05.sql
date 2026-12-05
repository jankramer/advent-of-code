#!/usr/bin/env duckdb -line -f
  with recursive
       buttons as (
         select content.trim(chr(10) || '[]').split('] [').unnest() as button
           from read_text('2026/src/bin/inputs/d05.in')
       ),
       results as (
         select n,
                button,
                least(
                  9999,
                  case
                    when button like '_'    then n * 10 + button[1]::int
                    when button like '*_'   then n * button[2]::int
                    when button like '/_'   then n // button[2]::int
                    when button like '_->_' then replace(n::string, button[1], button[4])::int
                    when button like 'oct'  then format('{:o}', n)::int
                    when button like 'bksp' then n // 10
                    else error('invalid button')
                  end
                ) as result
           from unnest(range(10000)) t(n),
                buttons
       ),
       solve(n, depth) as (
         select 0 n, 0 depth

          union distinct

         select result,
                depth + 1
           from solve, buttons
           join results
             on solve.n = results.n and buttons.button = results.button
           anti join recurring.solve as seen
             on seen.n = result
       )
select sum(n) filter (depth <= 3) p1,
       sum(n) p2
  from solve
