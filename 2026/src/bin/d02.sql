#!/usr/bin/env duckdb -line -f
  with recursive
       input as (select content.trim(chr(10)).split('').unnest() as instr from read_text('2026/src/bin/inputs/d02.in')),
       distances as (
         select split('roygbv', '')[a] a,
                split('roygbv', '')[b] b,
                ((b + 5 - a) % 6 + 1) dist
           from unnest(range(1, 7)) t(a),
                unnest(range(1, 7)) t(b)
       ),

       p1 as (select coalesce(lag(instr) over (), 'r') a, instr as b, from input),
       p2(a, b, dist, remaining) as (
         select 'r' as a,
                max_by(d.b, d.dist) b,
                max(d.dist) dist,
                max_by(
                  map_concat(
                    (select histogram(instr) from input),
                    map([d.b], [(select histogram(instr) from input)[d.b] - 1])
                  ),
                  d.dist
                ) as remaining
           from distances d
          where d.a = 'r'
          group by a

          union all

         select p2.b as a,
                max_by(d.b, d.dist) b,
                max(d.dist) dist,
                max_by(map_concat(p2.remaining, map([d.b], [p2.remaining[d.b] - 1])), d.dist) as remaining
           from p2
           join distances d on p2.b = d.a
          where p2.remaining[d.b] - 1 >= 0
          group by p2.b
       )
select (select sum(dist) as ans from p1 join distances using (a,b)) as p1,
       (select sum(dist) from p2) as p2
