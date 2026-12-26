"""
name: doubled_rate_bounded
# A learning rate in [0, 1] keeps twice the rate at most 2.
requires: 0 <= lr
requires: lr <= 1
ensures: 2lr <= 2
"""
