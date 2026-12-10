(defn T [n] (quot (* n (inc n)) 2))

(defn pass [s l o]
  (let [c (count s)]
    (letfn [(ch [i]
              (let [i (- i c)
                    ; largest integer $n$ such that $T_n\le i$.
                    n (long (quot (dec (Math/sqrt (inc (* 8 i)))) 2))
                    j (- i (T n)) r (- (* 2 n) j)]
                (if (< r c) r (recur r))))]
      (->> (range o (+ o l))
           (map #(nth s (ch %)))
           (clojure.string/join "")))))

(let [[s o l] (re-seq #"(?<=: ).+" (slurp *in*))
      o (dec (parse-long o))
      l (parse-long l)]
  (doseq [d [0 100000000000000]]
    (println (pass s l (+ o d)))))
