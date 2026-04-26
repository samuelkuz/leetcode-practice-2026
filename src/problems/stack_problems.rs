use std::collections::HashMap;

pub struct StackQ1BuildArrayWithStack {}

impl StackQ1BuildArrayWithStack {
    pub fn build_array(target: Vec<i32>, n: i32) -> Vec<String> {
        let mut result = Vec::new();

        let mut curr_idx = 0;

        for i in 1..=n {
            result.push("Push".to_string());

            let curr_num = target[curr_idx];

            if i != curr_num {
                result.push("Pop".to_string());
            } else {
                curr_idx += 1;
            }

            if curr_idx == target.len() {
                break;
            }
        }

        result
    }
}

/*
Java Solution:
    public List<String> buildArray(int[] target, int n) {
        List<String> result = new ArrayList<>();
        int curr_idx = 0;

        for (int i = 1; i <= n; i++) {
            result.add("Push");

            int curr_target = target[curr_idx];

            if (i != curr_target) {
                result.add("Pop");
            } else {
                curr_idx++;
            }

            if (curr_idx == target.length) break;
        }

        return result;
    }
*/

pub struct StackQ2EvalRPN {}

impl StackQ2EvalRPN {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack: Vec<i32> = Vec::new();

        tokens.iter().for_each(|token| {
            if token == "+" || token == "-" || token == "*" || token == "/" {
                // handle math operation
                let num2 = stack.pop().unwrap();
                let num1 = stack.pop().unwrap();

                if token == "+" {
                    stack.push(num1 + num2);
                }
                if token == "-" {
                    stack.push(num1 - num2);
                }
                if token == "*" {
                    stack.push(num1 * num2);
                }
                if token == "/" {
                    stack.push(num1 / num2);
                }
            } else {
                stack.push(token.parse::<i32>().unwrap());
            }
        });

        stack.pop().unwrap()
    }
}

/*
Java Solution:
    public int evalRPN(String[] tokens) {
        LinkedList<Integer> stack = new LinkedList<>();

        for (String token : tokens) {
            if (token.equals("+") || token.equals("-") || token.equals("*") || token.equals("/")) {
                int num2 = stack.pop();
                int num1 = stack.pop();

                switch (token) {
                    case "+":
                        stack.push(num1 + num2);
                        break;
                    case "-":
                        stack.push(num1 - num2);
                        break;
                    case "*":
                        stack.push(num1 * num2);
                        break;
                    case "/":
                        stack.push(num1 / num2);
                        break;
                }
            } else {
                stack.push(Integer.parseInt(token));
            }
        }
        
        return stack.pop();
    }
*/

pub struct StackQ3ExclusiveTime {}

impl StackQ3ExclusiveTime {
    pub fn exclusive_time(n: i32, logs: Vec<String>) -> Vec<i32> {
        let mut logs_parsed: Vec<(i32, String, i32)> = logs.iter().map(
            |log| {
                let mut iter = log.split(':');
                (
                    iter.next().unwrap().parse().unwrap(),
                    iter.next().unwrap().to_string(),
                    iter.next().unwrap().parse().unwrap(),
                )
            }
        ).collect();

        let mut call_stack: Vec<(i32, String, i32)> = Vec::new();
        let mut result_times = vec![0; n as usize];

        for log in logs_parsed {
            if log.1 == "start" {
                if let Some(top) = call_stack.last() {
                    result_times[top.0 as usize] += log.2 - top.2;
                }
                call_stack.push(log);
            } else {
                let start = call_stack.pop().unwrap();
                result_times[start.0 as usize] += log.2 - start.2 + 1;

                if let Some(top) = call_stack.last_mut() {
                    top.2 = log.2 + 1;
                }
            }
        }
        
        result_times
    }
}

/*
Java Solution:
    class Node {
        public int id;
        public String step;
        public int time;

        public Node(int id, String step, int time) {
            this.id = id;
            this.step = step;
            this.time = time;
        }
    }

    class Solution {
        public int[] exclusiveTime(int n, List<String> logs) {
            int[] result = new int[n];
            LinkedList<Node> stack = new LinkedList<>();

            for (String log : logs) {
                String[] split = log.split(":");
                Node current = new Node(Integer.parseInt(split[0]), split[1], Integer.parseInt(split[2]));

                if (current.step.equals("start")) {
                    if (!stack.isEmpty()) {
                        Node previous = stack.peek();

                        result[previous.id] += current.time - previous.time;
                    }

                    stack.push(current);
                } else {
                    Node previous = stack.pop();

                    result[previous.id] += current.time - previous.time + 1;

                    if (!stack.isEmpty()) {
                        Node start = stack.peek();
                        start.time = current.time + 1; 
                    }
                }
            }
            
            return result;
        }
    }
*/

pub struct StackQ4DiscountedPrices {}

impl StackQ4DiscountedPrices {
    pub fn final_prices(prices: Vec<i32>) -> Vec<i32> {
        let mut result = vec![0; prices.len()];
        let mut stack: Vec<(usize, &i32)> = Vec::new();
        
        for (i, price) in prices.iter().enumerate() {
            while let Some(top) = stack.last() {
                if price <= top.1 {
                    result[top.0] = top.1 - price;
                    stack.pop();
                } else {
                    break;
                }
            }
            stack.push((i, price));
        }

        while let Some(top) = stack.last() {
            result[top.0] = *top.1;
            stack.pop();
        }

        result
    }
}

/*
Java Solution:
    public int[] finalPrices(int[] prices) {
        LinkedList<Pair<Integer, Integer>> stack = new LinkedList();

        int[] result = new int[prices.length];

        for (int i = 0; i < prices.length; i++) {
            int price = prices[i];

            while (!stack.isEmpty() && price <= stack.peek().getValue()) {
                Pair<Integer, Integer> temp = stack.pop();
                result[temp.getKey()] = temp.getValue() - price;
            }

            stack.push(new Pair<>(i, price));
        }

        while (!stack.isEmpty()) {
            Pair<Integer, Integer> temp = stack.pop();

            result[temp.getKey()] = temp.getValue();
        }

        return result;
    }
*/

pub struct StackQ5DailyTemperatures {}

impl StackQ5DailyTemperatures {
    pub fn daily_temperatures(mut temperatures: Vec<i32>) -> Vec<i32> {
        let mut result: Vec<i32> = vec![0; temperatures.len()];
        let mut stack: Vec<usize> = Vec::new();

        for (index, temperature) in temperatures.iter().enumerate() {
            while stack.len() > 0{
                let stack_index = stack.last().unwrap().clone();
                if temperature > &temperatures[stack_index] {
                    result[stack_index] = (index - stack_index) as i32;
                    stack.pop();
                } else {
                    break;
                }
            }

            stack.push(index);
        }

        result
    }
}

/*
Java Solution:
    public int[] dailyTemperatures(int[] temperatures) {
        LinkedList<Integer> stack = new LinkedList<>();

        for (int i = 0; i < temperatures.length; i++) {
            int temperature = temperatures[i];

            while (!stack.isEmpty() && temperatures[stack.peek()] < temperature) {
                int prevTempIndex = stack.pop();
                temperatures[prevTempIndex] = i - prevTempIndex;
            }

            stack.push(i);
        }

        while (!stack.isEmpty()) {
            temperatures[stack.pop()] = 0;
        }

        return temperatures;        
    }
*/

pub struct StackQ6LargestRectangle {}

impl StackQ6LargestRectangle {
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        let mut max_area = 0;
        let mut stack: Vec<(usize, i32)> = Vec::new();

        for (idx, &height) in heights.iter().enumerate() {
            let mut start_idx = idx;
            
            while let Some(&(prev_idx, prev_height)) = stack.last() {
                if prev_height > height {
                    max_area = max_area.max(prev_height * (idx - prev_idx) as i32);
                    start_idx = prev_idx;
                    stack.pop();
                } else {
                    break;
                }
            }
            stack.push((start_idx, height));
        }

        for (idx, height) in stack {
            max_area = max_area.max(height * (heights.len() - idx) as i32);
        }

        max_area
    }
}

/*
Java Solution:
    public int largestRectangleArea(int[] heights) {
        int max = 0;
        LinkedList<Pair<Integer, Integer>> stack = new LinkedList<>();

        for (int i = 0; i < heights.length; i++) {
            int height = heights[i];
            int curr_idx = i;

            while (!stack.isEmpty() && stack.peek().getValue() > height) {
                Pair<Integer, Integer> prev = stack.pop();
                max = Math.max(max, prev.getValue() * (i - prev.getKey()));
                curr_idx = prev.getKey();
            }

            stack.push(new Pair<>(curr_idx, height));
        }

        for (Pair<Integer, Integer> curr : stack) {
            max = Math.max(max, curr.getValue() * (heights.length - curr.getKey()));
        }

        return max;
    }

*/

pub struct StackQ7ValidSubarrays {}

impl StackQ7ValidSubarrays {
    // AI-SUMMARY:
    // Purpose: This function counts the number of valid subarrays where the leftmost element is the smallest.
    // Key behavior: It iterates through the input array, maintaining a monotonically increasing stack of elements, and increments a counter by the stack's size for each element.
    // Side effects: None
    // Confidence: high
    pub fn valid_subarrays(nums: Vec<i32>) -> i32 {
        let mut stack: Vec<i32> = Vec::new();
        let mut count = 0;

        for &num in &nums {
            // Pop elements from the stack that are strictly greater than the current number
            while let Some(&top) = stack.last() {
                if num < top {
                    stack.pop();
                } else {
                    break;
                }
            }
            
            // Push the current number
            stack.push(num);
            
            // The size of the stack is exactly the number of valid subarrays ENDING at this number
            count += stack.len() as i32;
        }

        count
    }
}

/*
Java Solution:
    public int validSubarrays(int[] nums) {
        int result = 0;
        LinkedList<Integer> stack = new LinkedList<>();

        for (int num : nums) {
            while (!stack.isEmpty()) {
                if (num < stack.peek()) {
                    stack.pop();
                } else {
                    break;
                }
            }

            stack.push(num);
            result += stack.size();
        }

        return result;
    }
*/

pub struct StackQ8OceanViewBuildings {}

impl StackQ8OceanViewBuildings {
    pub fn find_buildings(heights: Vec<i32>) -> Vec<i32> {
        let mut stack: Vec<usize> = Vec::new();

        for (idx, &height) in heights.iter().enumerate() {
            while let Some(&stack_index) = stack.last() {
                if height >= heights[stack_index] {
                    stack.pop();
                } else {
                    break;
                }
            }
            stack.push(idx);
        }

        stack.into_iter().map(|idx| idx as i32).collect()
    }
}

/*
Java Solution:
    public int[] findBuildings(int[] heights) {
        ArrayDeque<Integer> stack = new ArrayDeque<>();

        for (int i = 0; i < heights.length; i++) {
            int height = heights[i];

            while (!stack.isEmpty()) {
                if (height >= heights[stack.peek()]) {
                    stack.pop();
                } else {
                    break;
                }
            }

            stack.push(i);
        }

        int[] result = new int[stack.size()];

        int i = stack.size() - 1;
        for (Integer idx : stack) {
            result[i] = idx;
            i--;
        }

        return result;
    }
*/

pub struct StackQ9VisibleMountains {}

impl StackQ9VisibleMountains {
    pub fn visible_mountains(peaks: Vec<Vec<i32>>) -> i32 {
        // Step 1: Convert peaks to intervals [start, end]
        let mut intervals: Vec<(i32, i32)> = peaks
            .into_iter()
            .map(|p| (p[0] - p[1], p[0] + p[1]))
            .collect();

        // Step 2: Sort by start (ascending), then by end (descending)
        intervals.sort_unstable_by(|a, b| {
            if a.0 != b.0 {
                a.0.cmp(&b.0)
            } else {
                b.1.cmp(&a.1)
            }
        });

        let mut visible_count = 0;
        let mut max_end = std::i32::MIN;
        let n = intervals.len();

        // Step 3 & 4: Sweep through and count
        for i in 0..n {
            // Check if this mountain is identical to its neighbor
            let is_duplicate = (i > 0 && intervals[i] == intervals[i - 1])
                || (i < n - 1 && intervals[i] == intervals[i + 1]);

            if !is_duplicate {
                // If it pushes past the furthest mountain we've seen, it's visible
                if intervals[i].1 > max_end {
                    visible_count += 1;
                }
            }
            
            // Always update the furthest reach
            max_end = max_end.max(intervals[i].1);
        }

        visible_count
    }
}

/*
Java Solution:
    public int visibleMountains(int[][] peaks) {
        int[][] intervals = new int[peaks.length][2];

        for (int i = 0; i < peaks.length; i++) {
            int[] peak = peaks[i];
            int[] interval = new int[2];
            interval[0] = peak[0] - peak[1];
            interval[1] = peak[0] + peak[1];
            intervals[i] = interval;
        }

        Arrays.sort(intervals, (a, b) -> {
            if (a[0] == b[0]) {
                return b[1] - a[1];
            }
            return a[0] - b[0];
        });

        int maxEnd = Integer.MIN_VALUE;
        int visible = 0;

        for (int i = 0; i < intervals.length; i++) {
            int[] interval = intervals[i];

            boolean isDuplicate = ((i > 0 && intervals[i][0] == intervals[i - 1][0] && intervals[i][1] == intervals[i - 1][1]) || (i < intervals.length - 1 && intervals[i][0] == intervals[i + 1][0] && intervals[i][1] == intervals[i + 1][1]));

            if (!isDuplicate) {
                if (interval[1] > maxEnd) {
                    visible += 1;
                }
            }

            maxEnd = Math.max(maxEnd, interval[1]);
        }
        
        return visible;
    }
*/