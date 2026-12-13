#include <string>

#ifndef DIALER_H
#define DIALER_H

using namespace std;

class dialer
{
  private:
    int position = 0;

  public:
    int rotate_dial(string);
    int get_position();
};

#endif