#!/usr/bin/env duckdb -line -f
  with input as (
           from read_text('2026/src/bin/inputs/d03.in')
         select unnest(
                  content
                    .split(chr(10))
                    .apply(lambda l, r: l.split('').apply(lambda value, c: struct_pack(r,c,value))),
                  recursive := 1
                )
        ),
        trees as (select r, c from input where value = '#'),
        part1 as (
          select count(*) as squares
            from trees p1
            join trees p3 on p3.r - p1.r = p3.c - p1.c and p3.r - p1.r > 0
            join trees p2 on p2.r = p1.r and p2.c = p3.c
            join trees p4 on p4.r = p3.r and p4.c = p1.c
        ),
        part2 as (
          select count(*) as rotated_squares
            from trees p1
            join trees p2 on p2.r - p1.r > 0 and p2.c - p1.c > 0
            join trees p3 on p3.r = p2.r + (p2.c - p1.c) and p3.c = p2.c - (p2.r - p1.r)
            join trees p4 on p4.r = p3.r - (p2.r - p1.r) and p4.c = p3.c - (p2.c - p1.c)
        )
select squares as p1,
       squares + rotated_squares as p2
  from part1, part2
