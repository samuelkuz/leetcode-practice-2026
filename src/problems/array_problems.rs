use std::collections::HashMap;

pub struct ArrayQ1Concatenation {}

impl ArrayQ1Concatenation {
    pub fn get_concatenation(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut result = vec![0; 2 * n];

        for (i, &x) in nums.iter().enumerate() {
            result[i] = x;
            result[i + n] = x;
        }
        result
    }
}

/*
Java solution:
    public int[] getConcatenation(int[] nums) {
        int n = nums.length;
        int[] result = new int[n * 2];

        for (int i = 0; i < nums.length; i++) {
            result[i] = nums[i];
            result[i + n] = nums[i];
        }

        return result;
    }
*/

pub struct ArrayQ2Shuffle {}

impl ArrayQ2Shuffle {
    pub fn shuffle(nums: Vec<i32>, n: i32) -> Vec<i32> {
        let mut result = vec![0; nums.len()];

        let mut curr_idx = 0;

        for i in 0..n {
            result[curr_idx] = nums[i as usize];
            curr_idx += 1;
            result[curr_idx] = nums[(i + n) as usize];
            curr_idx += 1;
        }

        result
    }
}

/*
Java Solution:
    public int[] shuffle(int[] nums, int n) {
        int[] result = new int[nums.length];

        int curr_idx = 0;

        for (int i = 0; i < n; i++) {
            result[curr_idx] = nums[i];
            curr_idx++;
            result[curr_idx] = nums[i + n];
            curr_idx++;
        }

        return result;
    }
*/

pub struct ArrayQ3MaxConsecutiveOnes {}

impl ArrayQ3MaxConsecutiveOnes {
    pub fn find_max_consecutive_ones(nums: Vec<i32>) -> i32 {
        let mut max_count = 0;
        let mut curr_count = 0;

        for num in nums {
            if num == 1 {
                curr_count += 1;
                max_count = max_count.max(curr_count);
            } else {
                curr_count = 0;
            }
        }

        max_count
    }
}

/*
Java Solution:
    public int findMaxConsecutiveOnes(int[] nums) {
        int max_count = 0;
        int curr_count = 0;

        for (int num : nums) {
            if (num == 1) {
                curr_count++;
            } else {
                curr_count = 0;
            }
            max_count = Math.max(max_count, curr_count);
        }

        return max_count;
    }
*/

pub struct ArrayQ4SetMismatch {}

impl ArrayQ4SetMismatch {
    pub fn find_error_nums(nums: Vec<i32>) -> Vec<i32> {
        let mut seen = vec![false; nums.len()];
        let mut duplicate = 0;

        for &num in &nums {
            let idx = (num - 1) as usize;
            if seen[idx] {
                duplicate = num;
            }
            seen[idx] = true;
        }

        // Position returns an Option<usize>, finding the first 'false' index
        let missing = seen.iter().position(|&x| !x).unwrap() as i32 + 1;

        vec![duplicate, missing]
    }
}

/*
Java Solution:
    public int[] findErrorNums(int[] nums) {
        int[] result = new int[2];
        boolean[] seen = new boolean[nums.length];

        for (int i = 0; i < nums.length; i++) {
            if (seen[nums[i] - 1]) {
                result[0] = nums[i];
            } else {
                seen[nums[i] - 1] = true;
            }
        }

        for (int i = 0; i < nums.length; i++) {
            if (!seen[i]) {
                result[1] = i + 1;
            }
        }

        return result;
    }
*/

pub struct ArrayQ5SmallerNumbersThanCurrent {}

impl ArrayQ5SmallerNumbersThanCurrent {
    pub fn smaller_numbers_than_current(nums: Vec<i32>) -> Vec<i32> {
        let mut clone = nums.clone();
        clone.sort();
        let mut map = HashMap::new();

        for (i, &num) in clone.iter().enumerate() {
            if !map.contains_key(&num) {
                map.insert(num, i as i32);
            }
        }

        let mut result = vec![0; nums.len()];

        for (i, &num) in nums.iter().enumerate() {
            result[i] = map[&num];
        }

        result
    }
}

/*
Java Solution:
    public int[] smallerNumbersThanCurrent(int[] nums) {
        int[] result = new int[nums.length];
        int[] sorted = nums.clone();
        Arrays.sort(sorted);
        HashMap<Integer, Integer> map = new HashMap<>();

        for (int i = 0; i < sorted.length; i++) {
            map.putIfAbsent(sorted[i], i);
        }

        for (int i = 0; i < nums.length; i++) {
            result[i] = map.get(nums[i]);
        }

        return result;
    }
*/

pub struct ArrayQ6FindDisappearedNumbers {}

impl ArrayQ6FindDisappearedNumbers {
    pub fn find_disappeared_numbers(nums: Vec<i32>) -> Vec<i32> {
        let mut seen = vec![false; nums.len()];

        nums.iter().for_each(|num| {
            seen[(num - 1) as usize] = true;
        });

        let mut result = Vec::new();

        seen.iter().enumerate().for_each(|(idx, saw)| {
            if !saw {
                result.push((idx + 1) as i32);
            }
        });

        return result;
    }
}

/*
Java Solution:
    public List<Integer> findDisappearedNumbers(int[] nums) {
        boolean[] found = new boolean[nums.length];

        for (int num : nums) {
            found[num-1] = true;
        }

        List<Integer> disappeared = new ArrayList<>();

        for (int i = 0; i < found.length; i++) {
            if (!found[i]) {
                disappeared.add(i + 1);
            }
        }

        return disappeared;
    }
*/

pub struct Q7 {}

impl Q7 {}

pub struct Q8 {}

impl Q8 {}

/*
Java Solution:

*/

pub struct Q9 {}

impl Q9 {}

/*
Java Solution:

*/

pub struct Q10 {}

impl Q10 {}

/*
Java Solution:

*/
