cat <<EOF "argument
EOF
continues"
body
EOF
cat <<EOF $(printf hi
)
body
EOF
