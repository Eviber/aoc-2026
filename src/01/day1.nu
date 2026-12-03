let values = open ($env.FILE_PWD)/input | lines
let values_counts = $values | reduce --fold {} {|it, acc| $acc | upsert $it ($acc | default 0 $it | get $it | $in + 1)}
let counts = $values_counts | transpose n count | sort-by count | get n | each {into int}
$counts | last 3 | math product | print
$counts | first 3 | math product | print
