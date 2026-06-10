#!/usr/bin/env python3
"""Generate CSV data for benchmarks."""

import csv
import random
from datetime import datetime, timedelta

try:
    from faker import Faker
    fake = Faker()
    USE_FAKER = True
except ImportError:
    USE_FAKER = False
    random.seed(42)

NUM_ROWS = 1_000_000
OUTPUT_FILE = "benchmark_data.csv"

CATEGORIES = ["electronics", "clothing", "food", "books", "toys", "sports", "home", "garden", "automotive", "health"]

def generate_row(row_num):
    if USE_FAKER:
        name = fake.name()
    else:
        name = f"Person_{row_num}"
    
    category = random.choice(CATEGORIES)
    amount = round(random.uniform(10.0, 10000.0), 2)
    
    start_date = datetime(2020, 1, 1)
    end_date = datetime(2024, 12, 31)
    days_range = (end_date - start_date).days
    created_at = (start_date + timedelta(days=random.randint(0, days_range))).strftime("%Y-%m-%d")
    
    return [row_num, name, category, amount, created_at]

def main():
    with open(OUTPUT_FILE, "w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["id", "name", "category", "amount", "created_at"])
        
        for i in range(1, NUM_ROWS + 1):
            writer.writerow(generate_row(i))
            
            if i % 100000 == 0:
                print(f"Generated {i:,} rows...")
    
    print(f"Done! Generated {NUM_ROWS:,} rows to {OUTPUT_FILE}")

if __name__ == "__main__":
    main()