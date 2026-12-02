c←'roygbv'
p←'obbvb'

⍝ Map color instructions to their 1-based indices, prepend a 1 entry
⍝ (the initial position), iterate over windows of pairs, compute the
⍝ "forward" distances between pair elements, and add all distances.
f←{+/((≢c)∘+)@(0∘≥)2-⍨/1,c⍳⍵}
f p

⍝ Sort the color indices in descending order, but with red first.
f p[⍒(1⌽c)⍳p]
