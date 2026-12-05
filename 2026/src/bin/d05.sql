#!/usr/bin/env duckdb -line -f

create or replace macro press_button(n, button) as
    least(9999, case
      when button like '_'    then n * 10 + button[1]::int
      when button like '*_'   then n * button[2]::int
      when button like '/_'   then n // button[2]::int
      when button like '_->_' then replace(n::string, button[1], button[4])::int
      when button like 'oct'  then format('{:o}', n)::int
      when button like 'bksp' then n // 10
      else error('invalid button')
    end);

  with recursive
       buttons as (
         select content.trim(chr(10) || '[]').split('] [').unnest() as button
           from read_text('2026/src/bin/inputs/d05.in')
       ),
       solve(n, depth) as (
         select 0 n, 0 depth

          union distinct

         select press_button(n, button),
                depth + 1
           from solve, buttons
           anti join recurring.solve as seen
             on seen.n = press_button(solve.n, button)
       )
select sum(n) filter (depth <= 3) p1,
       sum(n) p2
  from solve
