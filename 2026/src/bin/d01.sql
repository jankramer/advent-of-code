#!/usr/bin/env duckdb -line -f
  with input as (from read_csv('2026/src/bin/inputs/d01.in', names = ['id'])),
       counts as (select id, count(*) cnt from input group by id order by cnt)
select list_product(arg_max(id, cnt, 3))::int a,
       list_product(arg_min(id, cnt, 3))::int b
  from counts
