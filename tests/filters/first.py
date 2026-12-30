import warnings

import meets

warnings.filterwarnings("ignore", message="hidden by a thread, first")
meets.first_began.set()
meets.meet(meets.second_began)
