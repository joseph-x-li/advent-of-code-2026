lookup = {
  'r': 0,
  'o': 1,
  'y': 2,
  'g': 3,
  'b': 4,
  'v': 5,
}


sort_key = {
  'r': 0,
  'o': 5,
  'y': 4,
  'g': 3,
  'b': 2,
  'v': 1,
}

leap_matrix = [
[6,1,2,3,4,5],
[5,6,1,2,3,4],
[4,5,6,1,2,3],
[3,4,5,6,1,2],
[2,3,4,5,6,1],
[1,2,3,4,5,6],
]


# with open("test.txt", 'r') as f:
#   waypoints = f.read()
#   curr_location = "r"
#   dist = 0
#   for waypoint in waypoints:
#     dist += leap_matrix[lookup[curr_location]][lookup[waypoint]]
#     curr_location = waypoint

#   print(dist)

counts = {
  'r': 0,
  'o': 0,
  'y': 0,
  'g': 0,
  'b': 0,
  'v': 0,
}


def solve(waypoints):
  curr_location = "r"
  dist = 0
  for waypoint in waypoints:
    dist += leap_matrix[lookup[curr_location]][lookup[waypoint]]
    curr_location = waypoint

  return dist




with open("test.txt", 'r') as f:
  waypoints = f.read()
  print(solve(sorted(waypoints, key=lambda x : sort_key[x])))