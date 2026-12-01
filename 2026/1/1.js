process.stdin.resume();
process.stdin.setEncoding("utf8");

process.stdin.on("data", function (chunk) {
  const lines = chunk
    .toString()
    .split("\n")
    .filter((item) => item);
  // Write your code here

  // Parse all the ids from the input lines
  const ids = lines.map((line) => parseInt(line));

  // Create a map to count the occurrences of each id
  let countMap = new Map();
  ids.forEach((id) => {
    if (countMap.has(id)) {
      countMap.set(id, countMap.get(id) + 1);
    } else {
      countMap.set(id, 1);
    }
  });

  // Sort the ids based on their counts in descending order
  const sortedIds = Array.from(countMap.entries()).sort((a, b) => b[1] - a[1]);

  // Part 1: Print the product of the three most common ids
  console.log(sortedIds[0][0] * sortedIds[1][0] * sortedIds[2][0]);

  // Part 2: Print the product of the three least common ids
  console.log(
    sortedIds[sortedIds.length - 1][0] *
      sortedIds[sortedIds.length - 2][0] *
      sortedIds[sortedIds.length - 3][0],
  );
});
