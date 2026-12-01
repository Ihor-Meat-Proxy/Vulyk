
# UpdateRunItem


## Properties

Name | Type
------------ | -------------
`assignee` | string
`comment` | string
`status` | string

## Example

```typescript
import type { UpdateRunItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "assignee": null,
  "comment": null,
  "status": null,
} satisfies UpdateRunItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateRunItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


