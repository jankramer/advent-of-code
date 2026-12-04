#!/usr/bin/env duckdb -line -f
  with recursive
       input_p1 as (select row_number() over () as id, code from read_csv('2026/src/bin/inputs/d04.in', header = False, names = ['code'])),
       input_p2 as (select 1 as id, string_agg(code, '') as code from input_p1),

       seq(id, code, seq_len, valid) using key (id, code) as (
         select id,
                code,
                0 as seq_len,
                false as valid,
           from input_p1 -- runtime +/- 300ms
        -- from input_p2 -- runtime +/- 2.5 minutes

          union all

         select id,
                code,
                seq_len + 1,
                range(seq_len + 1)
                  .apply(lambda seq_idx:
                    range(seq_idx, len(code), seq_len + 1)
                      .apply(lambda idx: code[idx+1])
                      .list_reduce(lambda a, b: case when a = '?' then b when a = b or b = '?' then a end)
                  )
                  .list_position(null) is null
           from seq
          where not valid
       )
select sum(seq_len) from seq
